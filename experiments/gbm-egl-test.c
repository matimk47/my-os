// Build: gcc -o t gbm-egl-test.c -lgbm -lEGL -lGLESv2   Run: ./t /dev/dri/renderD<N>   Results: RESEARCH.md, R2
// Compositor path without a VT: GBM device -> EGL platform display -> GLES render into a scanout-capable GBM buffer -> dmabuf export
#include <stdio.h>
#include <fcntl.h>
#include <gbm.h>
#include <EGL/egl.h>
#include <EGL/eglext.h>
#include <GLES2/gl2.h>
#include <GLES2/gl2ext.h>
#include <string.h>
#define CK(c,m) do{ if(!(c)){ printf("FAIL %s egl=0x%x\n",m,eglGetError()); return 1;} printf("ok   %s\n",m);}while(0)
int main(int c,char**v){
 int fd=open(v[1],O_RDWR|O_CLOEXEC); struct gbm_device*g=gbm_create_device(fd); CK(g,"gbm_create_device");
 printf("     gbm backend: %s\n",gbm_device_get_backend_name(g));
 EGLDisplay d=eglGetPlatformDisplay(EGL_PLATFORM_GBM_KHR,g,0); CK(d,"eglGetPlatformDisplay");
 EGLint a,b; CK(eglInitialize(d,&a,&b),"eglInitialize"); printf("     EGL vendor: %s\n",eglQueryString(d,EGL_VENDOR));
 const char*x=eglQueryString(d,EGL_EXTENSIONS);
 const char*need[]={"EGL_EXT_image_dma_buf_import_modifiers","EGL_KHR_no_config_context","EGL_KHR_surfaceless_context","EGL_ANDROID_native_fence_sync","EGL_WL_bind_wayland_display"};
 for(int i=0;i<5;i++) printf("     %-42s %s\n",need[i],strstr(x,need[i])?"yes":"NO");
 eglBindAPI(EGL_OPENGL_ES_API); EGLint ca[]={EGL_CONTEXT_CLIENT_VERSION,2,EGL_NONE};
 EGLContext k=eglCreateContext(d,EGL_NO_CONFIG_KHR,0,ca); CK(k,"eglCreateContext"); CK(eglMakeCurrent(d,0,0,k),"eglMakeCurrent surfaceless");
 printf("     GL renderer: %s\n",glGetString(GL_RENDERER));
 PFNEGLQUERYDMABUFMODIFIERSEXTPROC qm=(void*)eglGetProcAddress("eglQueryDmaBufModifiersEXT");
 EGLuint64KHR m[64]; EGLint n=0; qm(d,GBM_FORMAT_XRGB8888,64,m,0,&n); CK(n>0,"dmabuf modifiers for XRGB8888");
 struct gbm_bo*o=gbm_bo_create_with_modifiers2(g,2560,1440,GBM_FORMAT_XRGB8888,m,n,GBM_BO_USE_RENDERING|GBM_BO_USE_SCANOUT);
 printf("     SCANOUT flag accepted: %s\n",o?"yes":"no");
 if(!o) o=gbm_bo_create_with_modifiers2(g,2560,1440,GBM_FORMAT_XRGB8888,m,n,GBM_BO_USE_RENDERING); CK(o,"gbm_bo 2560x1440");
 int df=gbm_bo_get_fd(o); CK(df>=0,"dmabuf export"); uint64_t mod=gbm_bo_get_modifier(o);
 EGLint ia[]={EGL_WIDTH,2560,EGL_HEIGHT,1440,EGL_LINUX_DRM_FOURCC_EXT,GBM_FORMAT_XRGB8888,EGL_DMA_BUF_PLANE0_FD_EXT,df,EGL_DMA_BUF_PLANE0_OFFSET_EXT,gbm_bo_get_offset(o,0),EGL_DMA_BUF_PLANE0_PITCH_EXT,gbm_bo_get_stride_for_plane(o,0),EGL_DMA_BUF_PLANE0_MODIFIER_LO_EXT,(EGLint)mod,EGL_DMA_BUF_PLANE0_MODIFIER_HI_EXT,(EGLint)(mod>>32),EGL_NONE};
 PFNEGLCREATEIMAGEKHRPROC ci=(void*)eglGetProcAddress("eglCreateImageKHR"); EGLImageKHR im=ci(d,0,EGL_LINUX_DMA_BUF_EXT,0,ia); CK(im,"dmabuf import as EGLImage");
 PFNGLEGLIMAGETARGETRENDERBUFFERSTORAGEOESPROC rs=(void*)eglGetProcAddress("glEGLImageTargetRenderbufferStorageOES");
 GLuint r,f; glGenRenderbuffers(1,&r); glBindRenderbuffer(GL_RENDERBUFFER,r); rs(GL_RENDERBUFFER,im); glGenFramebuffers(1,&f); glBindFramebuffer(GL_FRAMEBUFFER,f);
 glFramebufferRenderbuffer(GL_FRAMEBUFFER,GL_COLOR_ATTACHMENT0,GL_RENDERBUFFER,r); CK(glCheckFramebufferStatus(GL_FRAMEBUFFER)==GL_FRAMEBUFFER_COMPLETE,"framebuffer complete");
 glClearColor(1,0,.5,1); glClear(GL_COLOR_BUFFER_BIT); unsigned char p[4]={0}; glReadPixels(9,9,1,1,GL_RGBA,GL_UNSIGNED_BYTE,p);
 printf("     pixel %d,%d,%d\n",p[0],p[1],p[2]); CK(p[0]==255&&p[1]==0&&p[2]>120&&p[2]<135&&!glGetError(),"render into scanout buffer"); puts("PASS"); return 0; }
