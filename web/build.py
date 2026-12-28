#!/usr/bin/env python3
"""web/build.py halocline_web.wasm out.html : one self-contained page from page.html, the shader and the wasm module."""
import base64, pathlib, sys
here = pathlib.Path(__file__).parent
glsl = (here / '../src/shader.glsl').read_text()
def swap(a, b):
    global glsl
    assert a in glsl, a
    glsl = glsl.replace(a, b)
# Browsers on Windows translate GLSL to Direct3D, whose compiler inlines everything:
# estimate normals in a loop so the scene is only expanded once.
i = glsl.index('vec3 nor(vec3 p,float e){'); j = glsl.index('\n', i)
glsl = glsl[:i] + '''vec3 nor(vec3 p,float e){vec3 n=vec3(1e-7);
 for(int i=min(0,int(FRAME));i<4;i++){vec3 k=.5773*(2.*vec3(((i+3)>>1)&1,(i>>1)&1,i&1)-1.);n+=k*map(p+k*e*1.7).x;}
 return normalize(n);}''' + glsl[j:]
swap('n=normalize(vec3(lm(p+e.xyy),lm(p+e.yxy),lm(p+e.yyx))-d+1e-6);',
     'n=vec3(1e-6);for(int i=min(0,int(FRAME));i<4;i++){vec3 k=.5773*(2.*vec3(((i+3)>>1)&1,(i>>1)&1,i&1)-1.);n+=k*lm(p+k*.03);}n=normalize(n);')
page = (here / 'page.html').read_text()
page = page.replace('/*GLSL*/', '\n' + glsl).replace('/*WASM*/', base64.b64encode(pathlib.Path(sys.argv[1]).read_bytes()).decode())
pathlib.Path(sys.argv[2]).write_text(page)
print(len(page), 'bytes')
