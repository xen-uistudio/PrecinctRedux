#version 330
in vec2 at;
uniform sampler2D picture;
uniform vec4 gamma;
out vec4 result;
void main() { result = vec4(pow(texture(picture, at).rgb, vec3(gamma.x)), 1.0); }
