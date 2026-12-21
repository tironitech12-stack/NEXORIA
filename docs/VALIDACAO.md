Versão anterior. Consulte [estado atual](ESTADO_DO_JOGO.md) para as alterações e testes mais recentes.

# Validação e decisões técnicas

Ambiente Windows, Godot 4.8 em OpenGL na Radeon RX 580. Importação, cliente headless, fluxo de criação, conversa, painéis, mapa, retorno à sessão e captura com o lançador executados. A captura jogo.png mostra o cenário experimental. Testes de interface usaram bancos separados. O alinhamento de sprites com a câmera foi corrigido após inspeção da primeira imagem.

Rust passou em fmt, check, clippy e 12 testes. Os cenários cobrem repetibilidade, sobrevivência, realização de trocas e construção na demo, perfis, interrupção por ameaça, rota impossível, conservação na troca, isolamento de dados, morte, experimentação e recarga SQLite em memória. Benchmark local de 2.000 ticks com 12 agentes, 611,8 ms em debug e 12 abrigos. Medição só da simulação, sem disco, rede ou GPU. Sem teste de carga concorrente ou garantia de desempenho em outras máquinas.

## Contrato local

WebSocket em 127.0.0.1 porta 17342. JSON com op Hello, key com 64 dígitos hexadecimais e demo booleano. Depois, Poll para ler, Create com name, profile de 0 a 2 e look de 0 a 3 ou Talk com text até 220 caracteres. O servidor rejeita campos extras. Resposta completa v=1 com tick, error, tiles em ordem de linha, animals, people públicos e me privado. subjects só na demo sintética. O índice de posição é y × 64 + x. Logs pessoais guardam os últimos 150 registros e 24 conversas. A chave local é uma credencial de desenvolvimento. Chaves e conversas ficam em texto claro no banco. Não exponha o serviço à internet.

## Decisões

Rust serializa as decisões em uma única fila. Cada cenário usa um World Bevy com um recurso Land e um sistema de avanço, sem decomposição por componente individual ainda. Um tick equivale a um minuto simulado a cada 400 ms. A demo inicia ao ser acessada e avança em dobro. A transação SQLite substitui o snapshot integral antes da resposta de escrita. Isso facilita a retomada local e limita escala. O loop usa busca em largura e prioridades condicionais, com verificação dos insumos na conclusão. A conversa é determinística e dispensa LLM.

## Limites do protótipo

- Uma região fixa de 64 × 64, hidrografia fixa e distribuição de recursos por seed. Sem streaming de chunks, neblina, estações, clima, cavernas, mineração ou indústria. O mapa mostra a região toda.
- Fauna com deslocamento simples e ameaça. Sem cadeia alimentar, reprodução ou regeneração vegetal. O estoque de frutas é finito. Fisiologia simplificada, um ano por dia de simulação e infecção sem tratamento. Morte permanente.
- Amarras, faca, machado, uma construção e escambo de fruta por madeira. Os encontros geram confiança. Faltam ensino entre pessoas, contratos, governança, outras técnicas, economia ampla e memória de longo prazo.
- A interface agrupa funções em painéis. Sem orçamento de atributos, filtros de diário, tradução adicional, áudio, console completo ou integração opcional de IA. Há quatro aparências e três perfis.
- Apenas loopback e identidade local. Sem REST, deltas, recuperação de conta, autenticação de produção, banco distribuído ou suporte multi-planeta. O Linux tem script sem teste neste ambiente.

Atualização de ações — fome a cada 24 ciclos, sede a cada 16 e gasto de energia a cada 12. O painel mostra o estoque pessoal. A faca usa duas pedras e reduz a coleta de fibras de seis para três ciclos. O machado consome uma pedra, uma madeira e uma fibra e reduz o corte de sete para quatro ciclos. Descobertas determinísticas após o abrigo. Testada a migração de um banco antigo em cópia isolada.
Revisão seguinte: 14 testes Rust passaram, fluxo Godot de personalização e reconexão validado. Integração opcional de modelos com teste simulado. As notas de limitações anteriores sobre mineração e IA foram atualizadas no README.
