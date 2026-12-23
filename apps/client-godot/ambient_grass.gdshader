shader_type canvas_item;
// Vento no capim: a rajada atravessa o campo como onda; o pé do tufo não sai do lugar.
// INSTANCE_CUSTOM: x = fase da posição, y = 1/largura com o lado, z = tremor próprio.
uniform float gust = 0.0;
uniform float clock = 0.0;

void vertex() {
	if (VERTEX.y < -0.5) {
		float dir = gust < 0.0 ? -1.0 : 1.0;
		float lean = gust * (0.55 + 0.45 * sin(INSTANCE_CUSTOM.x - clock * 2.3 * dir)) + 0.05 * sin(clock * 3.1 + INSTANCE_CUSTOM.z);
		VERTEX.x += lean * INSTANCE_CUSTOM.y;
		VERTEX.y *= 1.0 - 0.28 * min(1.6, lean * lean);
	}
}
