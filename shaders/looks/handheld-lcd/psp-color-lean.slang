#version 450

/*
   Shader Modified: Pokefan531
   Color Mangler
   Author: hunterk
   License: Public domain
*/
// Shader that replicates the LCD Colorspace from a PSP 1000 Model --

// sf1-port copy (2026-12-15, LK5 #384): upstream's handheld/shaders/color/
// psp-color.slang from the pinned commit, with two changes wgpu's shader
// validator (naga) needs. Upstream sets the global `color_mode` from a
// uniform at file scope, and hands the colour matrix from the vertex stage to
// the fragment stage, where wgpu allows no matrices. Here the fragment stage
// reads `global.mode` and picks the matrix itself. The colours are the same.
// The vendored original is untouched.

layout(std140, set = 0, binding = 0) uniform UBO
{
	mat4 MVP;
	vec4 OutputSize;
	vec4 OriginalSize;
	vec4 SourceSize;
	float mode;
} global;

#pragma parameter mode "Color Profile (1=sRGB, 2=DCI, 3=Rec2020)" 1.0 1.0 3.0 1.0

#define target_gamma 2.2
#define display_gamma 2.2

/*
We'll define our color weights in this pattern:
	r,   rg,  rb,  0.0,  //red channel
	gr,  g,   gb,  0.0,  //green channel
	br,  bg,  b,   0.0,  //blue channel
	blr, blg, blb, lum   //alpha channel; we'll hide lum at the end, too
*/

const mat4 PSP_sRGB = mat4(
	0.965, 0.0425, 0.0175, 0.0,  //red channel
	0.185, 0.79, 0.01, 0.0,  //green channel
	-0.15, 0.1675, 0.9725, 0.0,  //blue channel
	0.0,  0.0,  0.0,  0.87   //alpha channel
); 

const mat4 PSP_DCI = mat4(
	0.79, 0.07, 0.0325, 0.0,  //red channel
	0.305, 0.77, 0.07, 0.0,  //green channel
	-0.095, 0.16, 0.8975, 0.0,  //blue channel
	0.0,   0.0,   0.0,   0.91  //alpha channel
); 

const mat4 PSP_Rec2020 = mat4(
	0.605, 0.10, 0.0325, 0.0,  //red channel
	0.385, 0.74, 0.0825, 0.0,  //green channel
	0.01, 0.16, 0.885,  0.0,  //blue channel
	0.0,   0.0,  0.0,   1.0  //alpha channel
); 

#pragma stage vertex
layout(location = 0) in vec4 Position;
layout(location = 1) in vec2 TexCoord;
layout(location = 0) out vec2 vTexCoord;

void main()
{
	gl_Position = global.MVP * Position;
	vTexCoord = TexCoord;
}

#pragma stage fragment
layout(location = 0) in vec2 vTexCoord;
layout(location = 0) out vec4 FragColor;
layout(set = 0, binding = 2) uniform sampler2D Source;

void main()
{
	int color_mode = int(global.mode);
	mat4 profile = PSP_sRGB;
	if (color_mode == 2) profile = PSP_DCI;
	else if (color_mode == 3) profile = PSP_Rec2020;

	// bring out our stored luminance value
	float lum = profile[3].w;

	// our adjustments need to happen in linear gamma
	vec4 screen = pow(texture(Source, vTexCoord), vec4(target_gamma)).rgba;

	screen = clamp(screen * lum, 0.0, 1.0);
	screen = profile * screen;
	FragColor = pow(screen, vec4(1.0 / display_gamma));
}