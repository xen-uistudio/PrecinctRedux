#version 400
layout(location=0) in vec2 pos;
layout(location=1) in vec4 color;
layout(location=2) in vec4 constant;
layout(location=3) in vec3 st; // s und t mal q, q = 1/Tiefe
layout(location=4) in vec4 box;
layout(location=5) in uvec4 mode;
uniform vec4 screen;
uniform vec4 view; // Breite und Mitte der Fläche im Bild
noperspective out vec4 vColor;
noperspective out vec3 vSt;
flat out vec4 vConstant;
flat out vec4 vBox;
flat out uvec4 vMode;
void main() {
    gl_Position = vec4((pos.x / screen.x * 2.0 - 1.0) * view.x + view.y, (1.0 - pos.y / screen.y * 2.0) * screen.z, 0.0, 1.0);
    vColor = color; vConstant = constant; vSt = st; vBox = box; vMode = mode;
}
