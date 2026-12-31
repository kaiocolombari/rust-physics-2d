# Rust 2D Physics Simulations Suite

Portfólio interativo de simulações físicas 2D desenvolvido em **Rust** utilizando **Macroquad**, com foco em arquitetura modular, métodos numéricos (Verlet / Euler Semi-Implícito) e modelagem estocástica.

## Simulações Incluídas

1. **Decaimento Radioativo (Estocástico / Monte Carlo)**
   - Modelagem probabilística de núcleos instáveis ($N(t) = N_0 e^{-\lambda t}$) usando o método de Monte Carlo por passo de tempo ($P = 1 - e^{-\lambda \Delta t}$).
   - Gráfico em tempo real comparando a curva de decaimento empírica com a curva exponencial teórica e marcador de meia-vida ($t_{1/2}$).
2. **Colisão Elástica de Partículas & Gás Ideal**
   - Simulação de corpo rígido circular com resolução de impulso e conservação de momento linear e energia cinética.
   - Espalhamento de partículas e variação térmica (ajuste de energia cinética / velocidade).
3. **Gravitação N-Corpos (Sistema Orbital)**
   - Integração orbital com suavização gravitacional (*softening*) para evitar singularidades em encontros próximos.
   - Rastro de trajetória (*trails*), criação interativa de corpos com velocidade inicial via clique e arraste do mouse.
4. **Dinâmica Molecular (Potencial de Lennard-Jones)**
   - Simulação de forças intermoleculares de atração de van der Waals e repulsão de Pauli: $V(r) = 4\varepsilon [(\sigma/r)^{12} - (\sigma/r)^6]$.
   - Visualização de formação de aglomerados (clusters) e transições de fase 2D.
5. **Pêndulo Duplo Caótico (RK4)**
   - Integração de equações diferenciais acopladas não lineares utilizando **Runge-Kutta de 4ª Ordem (RK4)** para alta precisão energética.
   - Demonstração visual de sensibilidade às condições iniciais (efeito borboleta) com múltiplos pêndulos simultâneos.

## Como Executar

Certifique-se de ter o [Rust e Cargo](https://rustup.rs/) instalados:

```bash
cargo run --release
```

*(Recomenda-se `--release` para desempenho máximo nas simulações de muitas partículas).*

## Controles Gerais

* **Teclas `1` a `5`**: Alterna instantaneamente entre as simulações.
* **`Espaço`**: Pausa / Retoma a simulação.
* **`R`**: Reinicia a simulação atual com novos parâmetros aleatórios.
* **Controles específicos**: Exibidos no painel superior esquerdo de cada simulação (cliques do mouse, ajuste de parâmetros com setas, etc.).
