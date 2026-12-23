shader_type canvas_item;
// Flora baixa: balança no vento, cede a quem passa e fecha à noite, tudo na placa de vídeo.
// COLOR traz os dados da figura (biomes.gd, paint_patch); menor que 2 é sombra comum.
uniform float clock = 0.0;
uniform float wind = 0.0;
uniform float dark = 0.0;
uniform float faint = 1.0; // com o mapa afastado as flores viram pontinhos: ficam mais discretas
uniform bool still = false;
uniform int crowd = 0;
uniform vec3 feet[16];

void vertex() {
	if (COLOR.r > 1.5) {
		float up = mod((COLOR.r - 2.0) * 64.0 - VERTEX.y + 0.25, 64.0) - 0.25;
		float side = mod(VERTEX.x - COLOR.g * 64.0 + 0.25, 64.0) - 0.25;
		vec2 root = floor(vec2(VERTEX.x - side + 12.0, VERTEX.y + up) + 0.5);
		vec2 m = mod(root, 256.0);
		float luck = fract(sin(m.x * 1.29 + m.y * 7.82) * 437.58);
		float soft = COLOR.a;
		// Flor: o quadro fechado (ou aberto, nos cactos) está logo à direita na folha.
		if (fract(COLOR.b) > 0.4 && dark > 0.28 + 0.34 * luck) {
			UV.x += 24.0 * TEXTURE_PIXEL_SIZE.x;
		}
		float lift = up / 24.0;
		float lean = (wind * 2.6 + sin(clock * (1.6 + luck) + root.x * 0.04 + root.y * 0.023) * (still ? 0.0 : 0.7)) * lift;
		float flat_ = 0.0;
		for (int i = 0; i < crowd; i++) {
			vec2 d = root - feet[i].xy;
			d.y *= 1.5;
			float f = (1.0 - smoothstep(5.0, 24.0, length(d))) * feet[i].z;
			lean += (d.x < 0.0 ? -1.0 : 1.0) * f * 8.0 * lift;
			flat_ = max(flat_, f);
		}
		VERTEX.x += lean * soft;
		VERTEX.y += up * 0.38 * flat_ * soft;
		if (COLOR.b > 0.95 && !still) {
			VERTEX.y += sin(clock * 0.9 + luck * 6.0) * 0.8;
		}
		COLOR = vec4(1.0, 1.0, 1.0, faint);
	}
}
