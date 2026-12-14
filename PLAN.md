# RPG de turno (ATB) — Planejamento

> 2026-11-17 · rascunho inicial

Um RPG de navegador com batalha por turnos em tempo ativo (ATB), no espírito do
Final Fantasy 7, publicado em `rpg.shiraori-games.com`: Modo História
single-player e Modo Online co-op, com todas as regras rodando no servidor.
O jogo é em inglês (padrão), com tradução para português nas configurações.

**Glossário** — termos do plano e o nome usado no código e no jogo (inglês).

| Termo | Código / jogo | Significado |
| --- | --- | --- |
| Mapa-múndi | `WorldMap` | O mundo inteiro, em quadrados: um por instância da superfície (`cell`) |
| Região | `Region` | Uma parte do mundo (Brookhollow, Burrowood, Valcrest) que agrupa instâncias; o nome aparece no quadrado quando difere do da instância |
| Instância | `Instance` | A área de uma peça vista de perto: nodes ligados por trilhas |
| Node | `Node` | Um ponto clicável dentro de uma instância (batalha, baú, NPC, saída, cidade…) |
| Trilha | `Trail` | Ligação tracejada entre dois nodes; pode estar bloqueada (item, quest, evento) |
| Safe zone | `SafeZone` | Zona de instância com 0% de chance de batalha |
| Emboscada | `Ambush` | Ataque de surpresa: ATB entre 60% e 90% para quem embosca; o lado emboscado começa com ATB 0% e **Distraído**. Funciona dos dois lados |
| Distraído | `Distracted` | Status: o próximo golpe recebido causa 150% de dano. Termina ao levar esse golpe ou quando a própria ATB chega a 100%. Visual: o ícone do status (e a mensagem de Emboscada) |
| Modo História | `Campaign` | Campanha single-player com os heróis fixos da história; no menu: **Campaign** / **Campanha** |
| Modo Online | `Multiplayer` | Multiplayer, com Personagens Online criados pelo jogador; no menu: **Multiplayer** |
| Herói | `Hero` | Personagem fixo da história: classe e crescimento de atributos definidos pelo jogo; os pontos de Mastery o jogador gasta |
| Personagem Online | `OnlineCharacter` | Personagem criado pelo jogador na tela de criação, só para o Modo Online |
| Classe | `Class` | Uma das 9 classes, as mesmas nos dois modos; sem evolução, do nível 1 ao 99 |
| Mastery Tree | `MasteryTree` | A árvore de habilidades da classe: habilidades com 5 níveis, pré-requisitos e pontos de Mastery |
| Instrutor | `Trainer` | NPC de cidade que reseta a Mastery Tree dos heróis da classe |
| Templo | `Temple` | Prédio de cidade onde o jogador salva o ponto de ressurreição (de graça) |
| Untradeable / Tradeable / Temporário | `Untradeable` / `Tradeable` / `Temporary` | Origem do item: história, Online, ou item com prazo |

---

## 1. Visão geral

Cada personagem tem uma barra que enche com o tempo e, quando cheia, libera um
comando. O tempo não espera ninguém (no modo Ativo), então decidir rápido
importa — mas sem exigir reflexo de jogo de ação.

**Pilares**

- **Batalha é o jogo.** Tempo corre, decisões rápidas importam.
- **Simples de ler.** Poucos atributos, poucas fórmulas, números visíveis na tela.
- **O servidor é a verdade.** Toda a simulação (batalha, mapa, itens, save) roda
  no servidor, nos dois modos — inclusive no Modo História. Sem isso, trapacear
  fica liberado para quem entende. Consequência: o jogo exige estar conectado.

**Modos de jogo**

| | Modo História | Modo Online (multiplayer) |
| --- | --- | --- |
| Personagens | Heróis fixos da história | Personagens Online, criados pelo jogador (5 slots por conta; até 3 jogando ao mesmo tempo) |
| Party | Até 3 (a campanha começa com 1 e cresce); um NPC da história pode entrar temporariamente e levar a 4 | 3; algumas instâncias permitem 4, 6 ou 8 |
| Classe e habilidades | Classe fixa por herói; a Mastery Tree da classe, com os pontos gastos pelo jogador; 2–3 habilidades só da história | Classe escolhida na criação e fixa; a mesma Mastery Tree da classe |
| Evolução de atributos | Automática, ritmo fixo por classe | O jogador distribui os pontos (o mesmo total por nível do herói da classe), ou deixa crescer como na história |
| Jogadores | Só single-player | Co-op |
| Liberação | Desde o início | Após certo ponto da história (por volta do nível 30; detalhar depois) |
| Exploração | Mundo inteiro, conforme a história avança | Conjuntos de zonas liberados pelo progresso no Modo História, mesmo que o jogador nunca tenha passado por elas |
| Personagens por conta | — | 5 slots |
| Itens e dinheiro | Só os da história (**Untradeable**) | Só os do Online (**Tradeable**, inclusive itens de evento) |
| Chat | Desligado | Global, party, mensagem privada e até 3 canais customizados por jogador |
| Mistura | Nada atravessa: heróis da história não entram no Online, Personagens Online não entram na história, e os itens e o dinheiro ficam no modo em que foram ganhos | — |

**Untradeable:** tudo que vem da história recebe essa tag — dinheiro, itens,
poções, equipamentos. Item Untradeable não pode ser negociado com outros
jogadores e só vale no Modo História; o que se ganha no Online nasce Tradeable
e só vale no Online.

**Inventário e dinheiro:** um só por conta **em cada modo**, compartilhado por
todos os personagens daquele modo (nada de inventário por personagem: o
comando Item mostra sempre a mesma bolsa). A wiki do jogador é da conta, nos
dois modos (é conhecimento).

**Temporário:** exceção rara (manter no mínimo possível). Item com prazo de
validade: não é Tradeable e não pode ser usado no Modo História.

**Escopo**

| | MVP (single-player) | Depois (web, multiplayer) |
| --- | --- | --- |
| Batalha | ATB completo, 3 heróis contra até 4 inimigos | Cada jogador controla 1+ heróis da mesma party |
| Conteúdo | 4 classes, ~11 inimigos, 2 chefes (ver Campanha: capítulo 1) | Mais classes, áreas, equipamentos |
| Progressão | XP e nível, conta e save no servidor | Personagens Online, trocas entre jogadores |
| Mundo | Mapa-múndi com trilhas, cidades e calabouços clicáveis | Lobby e salas de party |

Fora do escopo por enquanto: movimentação livre do personagem, PvP,
monetização.

---

## 2. Telas e estilo visual

O jogo é **ilustração + interface + efeitos**: nada de sprites animados nem de
personagem andando pela tela. Toda navegação é por clique em pontos de
ilustrações vistas de cima.

### Níveis de navegação

```
Mapa-múndi  ──clica na cidade──▶  Mapa da cidade  ──clica na Loja de Armas──▶  Janela da loja
  (trilhas)                        (prédios clicáveis)
     │                                    │
     └─clica no calabouço─▶ Mapa do calabouço (nós + trilhas) ──fala com NPC──▶ Cena de diálogo
```

| Tela | O que é | Interação |
| --- | --- | --- |
| Mapa-múndi | Por enquanto uma grade de **quadrados**, como no Ragnarok Online: um por instância da superfície, na cor do terreno, com o nome quando já explorada (névoa antes) e o quadrado atual destacado; calabouços ficam fora. A ilustração de verdade (escala de um mapa de SNES) vem depois, feita pelo autor | Só consulta (menu → Mapa do mundo) |
| Mapa da cidade | Visão detalhada da cidade, ainda de cima | Locais clicáveis: Loja de Armas, Loja de Poções, Guilda de Aventureiros, Hotel, Casas, entrada de Calabouço… cada um abre uma janela de interface ou uma cena de diálogo |
| Instância (campo, floresta, calabouço, zona de exploração…) | A área daquela peça do mapa-múndi vista de perto | Pontos ligados por trilhas **tracejadas**, algumas bloqueadas até ter um item, quest ou evento; pontos de batalha, baú, NPC, saída, chefe |
| Cena de diálogo | Fundo do local (interior da casa, caverna, floresta) + avatar do NPC num canto + caixa de diálogo embaixo, estilo visual novel | O avatar do jogador **nunca** aparece; escolhas de resposta na própria caixa |
| Batalha | Party de um lado, inimigos do outro, avatares estáticos; menu embaixo no estilo FF7 (design próprio) | Comandos no menu, por teclado ou mouse; barras de HP/MP/ATB de heróis e inimigos |
| Menu | Um botão **Menu** no mapa (Esc ou M): a party à esquerda (rola a partir de 7 heróis; um convidado leva o selo **Convidado** e não mostra as barras de crescimento; retrato, nível, HP/MP, barras do próximo nível e do Mastery, com a EXP total acumulada de cada uma; o mouse mostra a % do nível e quanto falta), os comandos à direita (Itens, Habilidades, Equipar, Status, Mapa do mundo, Wiki, Configuração, que tem os Créditos), Kalds e lugar embaixo. Itens: abas Itens, Equipamentos, Loot e Itens-chave; o que está sob o cursor é descrito embaixo (uma arma mostra o dano em cada tamanho); escolhe o item, depois em quem usar (repete até Esc). Equipar mostra também o dano por tamanho da arma e como muda ao trocar. Habilidades, Equipar e Status: escolhe o herói, e Q/E (PageUp/PageDown, ◀ ▶) passam entre os heróis sem voltar. Equipar: escolhe o slot, a lista mostra o que serve, com a diferença dos números da peça sob o cursor (setas ou mouse); confirmar troca. Habilidades: a árvore em ícones (um por habilidade, na cor do elemento; passiva branca e redonda; não aprendida escura com cadeado), o nome em cima e o nível embaixo; a habilidade sob o cursor mostra descrição, MP e a tabela dos 5 níveis; escolher a opção do próximo nível só prepara, **Aplicar** (Tab) confirma, **Desfazer** (C) volta; **Ver pré-requisitos** (L) acende as exigidas com o nível pedido, e o cursor segue andando até apertar L de novo | Interface pura; fora de batalha. Os botões do mapa (interagir, olhar, mural, emboscar, mover) continuam no mapa |

### Mundo, instâncias e fog of war

**Quadrados.** O mapa-múndi é uma grade: cada instância da superfície ocupa um
quadrado (`cell` no JSON da instância, `[coluna, linha]` a partir do canto de
cima à esquerda; dois nunca no mesmo). O mundo vai se "montando" conforme o
jogador explora: um quadrado ainda não visitado é névoa. Calabouços não têm
quadrado. É provisório: o autor vai desenhar o mapa de verdade.

**Instâncias fixas e coerentes.** Instâncias não são geradas aleatoriamente: são
sempre as mesmas. E o desenho de cada uma **tem que bater** com a posição dela no
mapa-múndi: estrada de leste a oeste no mundo = estrada de leste a oeste na
instância; nenhum lago que não exista no mundo.

Como isso é garantido por construção:

- **Uma única fonte de geografia** para o mundo inteiro: oceano, rios, lagos,
  estradas, florestas, montanhas, desertos, guardados como formas vetoriais.
- **Mapa-múndi** = essa geografia vista de longe, pouco detalhe.
- **Instância** = a mesma geografia recortada na área da peça e ampliada, com
  detalhe por cima (árvores individuais, pedras, cercas, construções). O detalhe
  vem de uma **semente fixa por peça**: sempre igual, sem desenhar árvore por
  árvore à mão.
- **Feito à mão por instância:** os pontos, as trilhas, os bloqueios e o conteúdo
  de cada ponto.

**Fog of war** — a mesma regra no mapa-múndi (por peça) e nas instâncias (por
ponto):

| Estado | Mapa-múndi (peça) | Instância (ponto) | Como chega nele |
| --- | --- | --- | --- |
| Oculto | Névoa densa | Névoa densa | Padrão |
| Meia névoa | Terreno visível e esmaecido, sem conteúdo | Ponto visível e esmaecido, sem saber o que é | Vizinho direto de onde o jogador está |
| Explorado | Visível por completo | Visível por completo, com tipo e conteúdo | Já passou por ali alguma vez |
| Terreno revelado | Terreno visível, sem conteúdo | Terreno visível; nodes e conteúdo continuam desconhecidos | Mapa (loja, drop, baú — um mapa pode revelar várias peças de uma vez) ou passar por ali de carruagem, montaria ou barco |

**Só andar a pé explora os detalhes** (nodes e o que há neles). Mapas e
transportes revelam apenas o terreno.

**Cada node tem uma descrição**, mostrada no painel abaixo do mapa enquanto o
jogador está nele (`place-<instância>-<node>`). Onde o node não tem mais nada a
fazer (caminho, baú aberto, luta vencida), **Enter/Z observa**; a tecla **L**
(e o botão "Observar") observa em qualquer node, inclusive saídas, lojas e
portas fechadas: mostra os **pensamentos do Tauryen** (opcionais).

- **Conversas da party** tocam **sozinhas** ao chegar num node que tenha uma
  ainda não vista cuja condição vale naquele momento (quem está na party,
  flags da história), **uma vez por save**. Se a trilha trouxe uma luta, a
  luta vem antes e a conversa toca na volta ao mapa; uma cena da história
  (na fila ou de chegada no node) também vem antes. Servem para desenvolver o
  caráter e a relação dos personagens e **nunca mexem no enredo**.
- **Pensamentos do Tauryen** (em itálico), ao Observar. Cada node tem conjuntos
  de pensamentos; vale o primeiro cuja condição bate (ex.: com Lyra junto,
  depois do Lich). Observar mostra **todas** as falas do conjunto em
  sequência, na mesma janela (▼ quando ainda há mais), e fecha depois da
  última; observar de novo recomeça.

Névoa em SVG: máscara com borda suave e textura de nuvem.

### Viagem

| Modo | Rota | Abre instâncias no caminho? | Ataques no trajeto | Chegada | Particularidades |
| --- | --- | --- | --- | --- | --- |
| A pé | Livre, peça por peça | **Sim, sempre** — obrigatório atravessar cada instância | Pelas regras de encontro da instância | Ponto de entrada da borda por onde veio | — |
| Carruagem | Roteiro fixo (como um ônibus) | Não: movimento automático mostrado no mapa-múndi, sem clicar em nada até chegar | Sim; após a batalha a carruagem segue viagem | Node fixo do destino | Morrer no trajeto = carruagem some. Revela o terreno por onde passa |
| Montaria | Escolhida pelo jogador no mapa-múndi | Não | Sim | Instância abre no node de entrada conforme a direção de onde veio | Alugada (vai embora ao chegar) ou própria (fica com o jogador). Revela o terreno por onde passa. Terrenos proibidos, já perceptíveis na meia névoa |
| Barco | Porto a porto, itinerário fixo por cidade | Não (viagem pelo mar) | Depende da rota: algumas seguras, outras não | Porto de destino | Cada porto liga só aos próximos (1 a 3 saltos); às vezes precisa baldeação (inspirado no sistema de barcos do Tibia). Revela o terreno por onde passa |
| Teleporte | Direto de um ponto a outro do mapa-múndi | Não | Não | Abre a instância do destino, sempre no mesmo node | Fontes: "Pergaminho para <destino>" (raro, destino fixo), Templos e Escolas de Magia das cidades, NPCs especiais (destinos específicos) |

**Montaria em peça oculta:** pode entrar, mas o jogador é desmontado
automaticamente e aparece no primeiro node de entrada daquela instância
(conforme o lado por onde chegou).

**Comida da montaria própria:**

- Montado: 1 comida a cada 3 peças do mapa-múndi.
- Desmontado (montaria acompanhando a pé): 1 comida a cada 30 nodes. Emboscadas
  contam como node — mesmo parado, o bicho come.
- Sem comida, ela vai embora.

**Morte e ressurreição:** o jogador ressuscita no último **Templo** salvo (como
no Tibia). Carruagem e montaria alugada desaparecem; montaria própria volta para
o estábulo da cidade desse Templo. Salvar no Templo não custa nada. Penalidade
por morte: a decidir.

**Ataques durante a viagem (carruagem, montaria, barco):** cada rota tem a sua
própria tabela de encontros, formada pelos monstros das peças por onde passa. Em
casos especiais e raros, um monstro que **não** pertence àquelas peças pode
emboscar a viagem (ex.: um dragão surgindo do nada no meio do caminho).

**Encontros:**

- Cada trilha tem uma **chance fixa de batalha, de 25% a 100%**, definida no
  conteúdo. A chance **não sobe** conforme se anda (diferente do Pokémon).
- **Safe zones:** zonas de instância com 0% por padrão (ex.: a parede quebrada
  do Esgoto 2: a trilha até ela não tem monstros, e Emboscar ali não acha nada).
- **Ferramentas e áreas secretas:** Corda, Lanterna e Pé de Cabra ficam com a
  party para sempre (uma de cada; não se vendem). Só se compram na **Loja de
  Ferramentas** de Valcrest (Corda 50, Lanterna 150, Pé de Cabra 250; o preço
  fica em `tools.json`), nunca em baú, e abrem trilhas secretas
  (`"when": {"tools": [...]}`) para tocas, ravinas, canos e cisternas com
  tesouro.
- **Nada some do mapa:** um node ou trilha que a história (ou a falta de uma
  ferramenta) mantém fechado aparece assim mesmo, com a passagem **em
  vermelho** (e o node com um anel vermelho); a névoa de guerra continua
  valendo. Tentar passar sempre responde: a ferramenta que falta ("Escuro
  demais para entrar sem uma lanterna"), senão a cena (`closedScene`, ex.:
  Lyra antes do relatório, os guardas do esgoto e do portão oeste) ou o
  lembrete (`closedNotice`, ex.: a grade antes do Lich) da trilha, senão "O
  caminho está fechado por enquanto".
- **Save num lugar que sumiu:** ao carregar, o jogador volta ao ponto
  principal da última cidade visitada (Guilda em Valcrest, Praça do Poço em
  Brookhollow); história e party ficam como estavam.
  Elas ficam no save de cada modo, como os itens.
- **Repelente:** zera a chance, mas **só contra monstros de nível inferior à
  média da party**.
- **Ordem dos sorteios ao andar de um node para outro:**
  1. chance de encontro da trilha (25–100%);
  2. se houve encontro, chance de **emboscada inimiga** (5% por padrão).

  Andando, só os inimigos emboscam; o jogador nunca embosca ao caminhar.
- **Emboscada inimiga:** ATB entre 60% e 90% para os inimigos, heróis com ATB
  0% e Distraídos.
- **Emboscada do jogador:** só pela ação **Emboscar** (botão na caixa abaixo do
  mapa ou tecla **A**), sem andar. Num node de batalha fixa (não chefe), ela
  embosca essa luta; em qualquer outro node que toque uma trilha com monstros,
  procura um dos grupos dessas trilhas (nunca um chefe: lutas com chefe, como o
  Grosk e o Lich Ferido, **nunca têm emboscada** de nenhum dos lados, e
  emboscar no node de um chefe já vencido traz só os monstros das trilhas). A
  batalha começa sempre; o **efeito de emboscada acontece com 20% de chance** (base; aumenta com
  itens, habilidades e outros — detalhar depois). Com efeito: ATB entre 60% e
  90% para a party, inimigos com ATB 0% e **Distraídos**, e o primeiro turno
  fica **pausado** (mesmo no modo Ativo) até cada herói ter uma ação escolhida.
  Sem efeito: batalha normal. Ao emboscar o jogador **nunca** é emboscado.
- **Aviso:** toda emboscada é anunciada no topo do campo nos primeiros 3 s da
  batalha ("Emboscada!" quando os monstros atacam de surpresa, "Ataque
  surpresa!" quando é a party).
- **Status Distraído (Distracted)** (vale para os dois lados): cada combatente
  emboscado fica Distraído — avatar virado de costas — até o que acontecer
  primeiro:
  1. levar um golpe — esse golpe causa 150% de dano e ele se vira;
  2. a própria ATB chegar a 100% — ele se vira sozinho, sem ter sido atingido.

  Ex.: num 3v3, dois heróis atacam o inimigo A e o terceiro ataca o B. O
  primeiro golpe em A causa 150% e A se vira, então o segundo já é normal; o golpe
  em B causa 150%. O inimigo C segue Distraído até ser atingido ou até a ATB dele
  encher.
- **Chance de ser emboscado:** base da região/trilha (floresta densa > campo
  aberto), modificada por atributos da party (Agility, Luck) e por itens e habilidades
  (detalhar quando chegarmos em itens e skills).

**Estruturas de dados que isso exige:**

- Grafo de peças do mundo (vizinhança por borda).
- Por instância: um ponto de entrada por borda vizinha + ponto fixo de chegada
  por teleporte/montaria.
- Rotas de carruagem (sequência de peças) e grafo de portos (arestas de 1 a 3
  saltos).
- Por trecho/peça: chance de encontro e tabela de monstros com nível.

### Batalha (layout)

```
┌──────────────────────────────────────────────────────────┐
│ [av] Kael            ›  ›  ›  ›  ›  ›  ›    [av] Lobo     │
│      HP ▓▓▓▓░ MP ▓░        (azul: aliado)        HP ▓▓▓░  │
│      ATB ▓▓░  Corte     ‹  ‹  ‹  ‹  ‹  ‹      ATB ▓░ Mordida│
│ [av] Lyra   HP/MP/ATB      (vermelho: inimigo)  [av] Lobo │
├──────────────────────────────┬───────────────────────────┤
│ Kael                          │ Descrição                 │
│ ▶ Atacar                      │ Dano mágico de fogo em um │
│   Magia                       │ inimigo.                  │
│   Técnica                     │ 4 MP                      │
│   Item                        │                           │
└──────────────────────────────┴───────────────────────────┘
```

**Posições:** aliados sempre à **esquerda**, monstros à **direita**. Cada lado
tem um grid invisível de 5 linhas (1 a 5, de cima para baixo) × 3 colunas,
lidas **A, B, C | C, B, A** através do campo (A na borda de fora, C mais perto
do centro), e cada quantidade de combatentes ocupa células fixas:

| Qtd. | Células |
| --- | --- |
| 1 | A3 |
| 2 | A2, A4 |
| 3 | A2, A3, A4 |
| 4 | A1, A5, B2, B4 |
| 5 | A1, A3, A5, B2, B4 |
| 6 | A1, A3, A5, B2, B3, B4 |
| 7 | A1, A2, A4, A5, B2, B3, B4 |
| 8 | A1, A2, A4, A5, B2, B3, B4, C3 |
| 9 | A1, A2, A4, A5, B2, B3, B4, C1, C5 |
| 10 | A1, A2, A4, A5, B1, B3, B5, C2, C3, C4 |
| 11 | A1–A5, B1, B2, B4, B5, C2, C4 |
| 12 | A1–A5, B1, B2, B4, B5, C2, C3, C4 |
| 13 | A1–A5, B1–B5, C1, C3, C5 |
| 14 | A1–A5, B1–B5, C1, C2, C4, C5 |
| 15 | todas |

O campo tem altura fixa (acompanha a tela, sem cortar ninguém). A formação
é **compacta**: as colunas têm lugar fixo (C junto do centro, A por fora,
mesmo quando só a A está em uso), com espaçamento curto entre colunas e
linhas, em vez de se espalhar pelo campo. Assim fica claro quem enfrenta quem. Cada combatente é
compacto (avatar com os detalhes ao lado; nos aliados os detalhes ficam do
lado de fora, para as linhas de alvo não cruzarem as barras) e **cresce quando
há poucos na luta**: até 3 por lado, 130%; até 6, 112%; mais que isso, 100%.
As linhas de alvo são finas, com setas pequenas e suaves.
**Todos, heróis e inimigos, mostram HP, MP (quando têm), ATB e a próxima ação**
junto do avatar; os números de HP/MP têm uma barra logo abaixo. A barra de HP
de todos fica **vermelha abaixo de 30%** do total.

**Números** (dano, cura, MP) nascem ao lado do avatar, do lado virado para o
centro do campo (sem cobrir as iniciais nem o avatar de cima), sobem um pouco e
somem de uma vez, sem fade, com contorno preto grosso. Cor pelo que causou: branco físico
(Neutro), roxo veneno e **uma cor por elemento** (o do golpe: o da ação, ou o
da arma ou da flecha num golpe físico elemental; vale para cada golpe de um
combo, e o combo continua amarelo); o crítico é maior e grita
("152!!!"), sem cor própria (o vermelho parecia Lava). A Queimadura aparece na
cor do Fogo. Vento usa o
mesmo verde da cura e Água o mesmo azul do MP, por isso cura e MP aparecem como
"+120 HP" e "+30 MP". A absorção (mesmo elemento) aparece como cura.

**Status** aparecem embaixo do avatar como **ícones SVG próprios** em quadradinhos
(o nome fica no tooltip). Em todo status com duração, a **borda do quadrado é
um relógio**: começa cheia e vai sumindo em sentido horário a partir do topo
conforme o tempo acaba. Positivos têm borda azul; negativos, vermelha. Status
sem duração (Distraído) ficam com a borda cheia; o Analisado leva um ∞.

**Painel de comandos** (embaixo do campo, onde antes ficavam as barras da
party): à esquerda a janela **Ação**, com o nome do herói que escolhe e os
comandos; à direita a janela **Descrição**, com o que faz a entrada sob o
cursor e o custo (MP de magias e técnicas, quantidade de um item), com o
**Poder** ao lado do MP nas habilidades de dano ou cura ("20 MP · Poder 24 ×
2"; a tela de Habilidades e a wiki mostram o Poder do mesmo jeito). O texto de
uma habilidade, em todo lugar (batalha, tela de Habilidades, wiki), tem duas
partes: a **descrição**, o que ela é no mundo do jogo, sem números
("Condiciona a mente a sempre retribuir o atacante com um golpe quando for
atacado"); e abaixo, **em verde**, uma linha por número ou regra, já com o que
os traits escolhidos somaram ("Contra-ataque +32%", "Atordoamento 3 s",
"Exige arma elemental"), mais o que não cabe nelas ("Alvos +1", "Chance de
crítico +20%"). Poder e MP ficam no canto, nunca nas linhas. Abre para o
**primeiro herói da lista sem ação escolhida**; o herói que escolhe fica
destacado no campo.

**Grades de Magia, Técnica e Item:** 3 colunas × N linhas, como no FF7, só
com o que o herói **tem**, sem espaços vazios, na ordem de
`content/menus.json` (ofensivas, depois suporte, depois alterações de
status); o custo de MP fica na janela de descrição. Itens
seguem a mesma ordem (só os que estão na mochila). A ordem poderá ser trocada
nas configurações no futuro.

**Controles:** teclado e mouse, os dois sempre válidos. Teclado: ←→ trocam de
coluna e ↑↓ de linha, Enter/Z confirma, Esc/X volta, **Tab troca de herói**
(entre os que ainda não têm ação). O herói no menu fica nele até receber a
ação ou até o Tab: outro herói cuja barra enche no meio da escolha espera a
vez, nunca toma o menu. **T alterna Active/Wait.** Na escolha de alvo as setas andam pela
formação como ela aparece na tela: **↑↓ trocam de linha e ←→ de coluna** (o
alvo mais perto naquela direção; passando da borda, volta pelo outro lado).
Curas começam no próprio herói, ataques no primeiro inimigo vivo.
**C cancela uma ação escolhida:** a 1ª vez escolhe de quem (começa pelo herói
selecionado; Tab/setas trocam), a 2ª confirma; Esc/X sai sem cancelar. Se a
ATB daquele herói encher e a ação sair antes, o cancelamento para no meio.

**Memória de ação** (opção na tela de batalha, botão ou tecla M; preferência do
navegador): cada herói lembra o último comando e alvo. Ligada, o menu do herói
abre com o cursor nesse comando, o submenu no mesmo feitiço/item e a seleção de
alvo no mesmo alvo (ou no primeiro válido, se ele caiu). **Segurar Z/Enter**
repete o último comando de uma vez, alvo incluído; segurando direto, cada herói
que fica sem ação repete o seu. Desligada, segurar não faz nada.

**Intenção e ação escolhida:** cada inimigo escolhe a próxima ação **assim que
começa a carregar a ATB** (no início da batalha, antes dos heróis) e a anuncia
por inteiro: o **nome da ação** aparece embaixo dele ("Mordida", "Fogo",
"Poção") e uma **linha vermelha** vai dele até cada alvo (uma por alvo numa
ação em área; nenhuma quando o alvo é ele mesmo). A ação escolhida de um herói
aparece do mesmo jeito, com **linha azul**. As linhas levam **setas ao longo do
caminho** mostrando o sentido; quando dois combatentes miram um no outro, as
duas linhas viram **curvas** abertas para lados opostos, para nenhuma esconder
a outra. Nada fica em surpresa: saber o golpe pesa mais na decisão do que
adivinhar. Se a escolha do inimigo deixa de ser possível no meio do caminho
(alvo caiu, MP acabou), ele escolhe de novo. Ao encher a ATB, executa o que
anunciou.

**Sons:** cada tipo de ação tem seu efeito sonoro, gravado de instrumentos
de uma SoundFont (GeneralUser GS; fonte em `audio/effects.json`):
- **Golpes:** golpe e crítico, e um som para cada um dos 14 elementos.
- **Efeito do elemento:** Weak e Resist soam junto com o golpe; o Immune soa sozinho, sem golpe.
- **Outros:** errou, status resistido, veneno.
- **Recuperação:** cura de HP e de MP, cada uma com o seu som, e reviver.
- **Ações e fim de luta:** status, guarda, item, nocaute, ação escolhida, vitória e derrota. Opção liga/desliga na tela de batalha (preferência do navegador).

**Música:** cada lugar tem a sua (ou silêncio), e cada chefe a dele, que
toca só durante a luta. Uma batalha comum mantém a música do lugar. A troca
é em fade. Com chuva, o som da chuva (com trovão ao longe) toca por baixo.
Volume da música e dos efeitos no Config (0–100%, de 25 em 25). Quem toca o
quê:

| Lugar ou chefe | Música |
| --- | --- |
| Brookhollow | Wheatfield Dawn |
| Floresta de Burrowood | Thornwood Path |
| Ravinas de Burrowood | Windworn Gorge |
| Valcrest | Guildhall Gate |
| Esgoto 1 / Esgoto 2 | Sewer Depths / Sewer Depths II |
| Planícies a oeste de Valcrest | Brookside Plains |
| Grosk (acampamento goblin) | Hobgoblin Chief |
| Lich | The Lich Awakens |
| Elemental da Água | Brookside Storm |
| Harpia de Prata | Silver Talons |

Avatares **não se movem**. Os únicos efeitos são de ataque e habilidade,
desenhados **sobre o avatar alvo**: corte de espada, flecha cravando, chamas,
gelo, raio, brilho de cura, número de dano subindo, avatar piscando/tremendo de
leve.

### Estilo de arte

**Vetor plano (SVG)** em todo o jogo, para nada parecer peça de jogos diferentes:

- **Paleta única** (arquivo de tokens compartilhado) — mapas, avatares, fundos e
  interface usam só ela.
- **Contorno escuro** de espessura fixa por escala; sombreamento em 2–3 tons
  chapados, sem gradiente.
- **Biblioteca de peças** reutilizadas: árvore, rocha, telhado, parede, água,
  ponte; para avatares, rosto, olhos, boca, cabelo, roupa, acessório.
- **Avatares montados por peças** (como um criador de personagem): heróis, NPCs e
  monstros no mesmo traço; variações de cor/elemento e "versão chefe" a partir da
  mesma base.
- **Fundos de diálogo:** ~10–15 reutilizáveis (casa, taverna, loja, guilda,
  caverna, floresta, praia, castelo…).
- Monstros simples e diretos (lobo, slime, morcego, esqueleto, serpente) — a
  gameplay está no mapa, na batalha e nos menus, não na arte.
- Inspiração de clima: mapa de SNES visto de cima, colorido e legível. Mundo e
  geografia próprios — nada copiado de jogos existentes.

---

## 3. Sistema de batalha (ATB)

O tempo da batalha avança em **ticks fixos de 100 ms**. A cada tick, a barra ATB
de cada combatente vivo enche conforme a sua velocidade; quem chega a 100% pode
agir. A ação escolhida **resolve no mesmo tick** em que a barra enche;
barras que enchem juntas agem na ordem em que encheram. Ninguém espera a
ação de outro: o jogo não tem animação que ocupe tempo, e no multiplayer
uma fila global faria cada jogador esperar os outros.

### Ciclo de um combatente

```
            ┌───────────────────────────────────────────┐
            ▼                                           │ resolve no
   ┌──────────────┐  barra 100%  ┌──────────┐  comando  │ mesmo tick,
   │  Carregando  │ ───────────▶ │  Pronto  │ ──────────┤ barra = 0
   │ (barra enche)│              │ (escolhe)│           │
   └──────────────┘              └──────────┘           │
          ▲                                             │
          │ Sono acaba / revive                         │
   ┌──────────────┐                                     │
   │  Parado      │ ◀─── Sono, Stop, KO ────────────────┘
   └──────────────┘
```

A ação de quem está **fora do tempo** (Timeless) espera até ele voltar. No
modo **Espera**, o relógio da batalha (barras, duração e pulsos de status)
para enquanto um herói não tem comando; só o prazo de uma fuga oferecida
corre.

### Barra ATB

```
ganho por tick = BASE × (min(Agility, 255) + 155) / 205 × mod_status
```

- `BASE = 1,25%` → Agility 50 enche a barra em **8 s**; Agility 100, em
  ~6,5 s; Agility 1, em ~10,6 s. **Teto: Agility 255 enche em 4 s**, e nada
  acima disso acelera mais (com Haste, 2 s). Vale igual para heróis e inimigos:
  tempo de sobra para decidir sem a batalha arrastar.
- `mod_status`: Haste = 2, Slow = 0,5, Stop/Sono = 0, normal = 1.
- Ao agir, a barra volta a 0.
- **A ação é escolhida a qualquer momento enquanto a ATB não está cheia**, e
  executa quando ela enche. Para trocar de ação é
  preciso **cancelar** a escolhida antes (tecla C); cancelar **zera a ATB**
  daquele herói. Depois que a ATB encheu, não dá mais para cancelar.
- Início da batalha: barras começam em valor aleatório de **0–90%**; os
  inimigos escolhem suas ações primeiro, depois os heróis.
  **Emboscada** (seção 2): quem embosca começa com ATB entre **60% e 90%**; o
  lado emboscado começa com ATB **0%** e **Distraído** — o próximo golpe em cada
  um causa 150%, até ser atingido ou a própria ATB encher. Vale para os dois
  lados. Quando é a party que embosca, o primeiro turno fica pausado até cada
  herói ter uma ação, em qualquer modo de tempo.

### Modos de tempo

- **Ativo:** o tempo nunca para. Herói cuja ATB enche **sem ação escolhida**
  faz um **ataque básico num alvo aleatório**. Único modo do multiplayer.
- **Espera:** todas as ATBs (e o resto da batalha) **pausam enquanto algum
  herói do jogador está sem ação escolhida**. O primeiro turno começa com as
  barras parciais da abertura; depois, cada herói que age volta a 0 e a
  batalha espera a próxima escolha dele. Só no single-player — online, um
  jogador não pode congelar a party. Padrão do Modo História e do sandbox.
- **Velocidade:** multiplicador global de 0,5× a 2× nas opções (só no Modo História).

### Comandos

| Comando | O que faz | Custo |
| --- | --- | --- |
| Atacar | Dano físico num alvo | — |
| Magia | Dano elemental, cura ou status | MP |
| Técnica | Habilidade física da classe (Provocar, Roubar, Golpe Gêmeo…) | MP |
| Item | Poções de Vida e de Mana, Antídoto, Pedra da Revivência | Item do inventário |

**Toda técnica e toda magia gastam MP**, de heróis e de monstros. Não gastam: o
ataque comum, os itens usados pelo comando Item, as passivas, **Identificar**
(0 MP) e a Fuga (técnica de monstro ou evento da história, nunca do herói).
As técnicas custam menos que as magias, e o MP base das classes é mais alto
para isso. O monstro sem MP para nada usa o ataque comum. O MP de cada monstro é ajustado para isso,
ninguém tem teto de MP (nem de HP; ver Atributos). **Silêncio**
impede magias; **Exausto** impede técnicas. A Mastery Tree mistura técnicas e
magias na mesma árvore.

**Itens de missão** (`content/world/quest-items.json`) são outra coisa: a
party os carrega até uma cena os tomar (Lyra entrega as Pílulas de Cura a
Garrick). Não entram na batalha, não se usam nem se vendem; um monstro pode
deixá-los ao cair (sempre), e a janela da party os lista ao lado das
ferramentas.

**Consumíveis** (`content/items.json`; cada poção cura um valor sorteado na
faixa, mais o bônus de Vitality ou Spirit de quem recebe):

| Item | Efeito | Raridade | Onde |
| --- | --- | --- | --- |
| Light Health Potion | +200~300 HP | Comum | Lojas, monstros fracos; o Tauryen começa com 8 |
| Health Potion | +400~560 HP | Comum | Monstros (pouco frequente) |
| Strong Health Potion | +1200~1600 HP | Rara | Chefes (frequente), alguns monstros fortes |
| Light Mana Potion | +35~50 MP (50 Kalds) | Comum | Lojas, monstros fracos; o Tauryen começa com 4 |
| Mana Potion | +80~120 MP | Comum | Monstros |
| Strong Mana Potion | +200~280 MP | Rara | Chefes |
| Antidote | Cura Veneno | Comum | Lojas, monstros venenosos |
| Revival Stone | Revive com 15% do HP | Comum | Lojas, chefes |
| Twin Tonic | +300~400 HP e +50~75 MP | Rara | Sapos, ratos mutantes, crocodilos, carneiros, Elites |
| Mending Incense | +250~350 HP em toda a party | Rara | Trolls, javalis, lagartos, Elites e Minibosses |
| Waking Salts | Cura Sono | Comum | Hobgoblins, víboras, javalis, carneiros, Elites |
| Nerve Tonic | Cura Paralisia | Comum | Os mesmos das Waking Salts |
| Honey Lozenge | Cura Silêncio | Comum | Morcegos do esgoto, sapos, harpias, espíritos |
| Bracing Tea | Cura Exaustão | Comum | Os mesmos da Honey Lozenge |
| Clear-Eye Drops | Cura Cegueira | Comum | Goblins, saqueadores, morcegos, Matriarca |
| Cleansing Draught | Cura Doença | Comum | Gosmas ácidas, zumbis, abutres, Elites e Minibosses |
| Soothing Salve | Regen por 45 s | Comum | Lobos, trolls, sanguessugas, lagartos, abutres |
| Ironbark Salve | Barreira por 30 s | Rara | Caranguejos, trolls, gárgulas, rastejadores |
| Quicksilver Draught | Pressa por 30 s | Rara | Gaviões, harpias, gárgulas, espíritos, gosmas |
| Dawnstone | Revive com 60% do HP | Rara | Chefes (10%) |

O **Boticário** vende só o básico: Light Health Potion, Light Mana Potion,
Antidote e Revival Stone. O resto vem dos monstros, e cada um tende a deixar
o remédio do que ele mesmo causa (quem cega deixa colírio, quem faz dormir deixa
sais); os Elites e Minibosses deixam os raros com mais frequência.
**Cada item cura no máximo 1 status** (`content-check` recusa mais): itens
que curam vários virão depois, como drops muito raros. Atordoamento,
Lentidão, Queimadura e Sangramento não têm item que cure.

As poções de HP curam na escala do HP dos heróis: a leve dá ~40% de um
guerreiro no nível 1 e ~20% no 10; a média, ~35% no 10; a forte, ~60% no 17.

As **Healing Pills** continuam: são item de missão (o Grosk as usa e a
história as entrega). A **Revival Stone** traz o aliado de volta com o MP que
ele tinha quando caiu (cair não gasta MP).

**Itens etc** (`content/world/loot.json`, "loot"): partes de monstros e
bugigangas que **só servem para vender**, em qualquer loja, pelo preço deles.
Cada monstro deixa de 1 a 3 tipos (comuns pagam pouco, raros pagam mais). A
wiki tem a lista, com o que a loja paga e quem deixa cada um.

**Não existe o comando Defender.** Defender virou **Guarda**, uma técnica
**passiva**: cada golpe físico recebido tem uma chance de ser defendido (a da
habilidade: 15% na Postura de Guarda, a do nível no Bloqueio com Escudo), causando metade do dano (só o som avisa; não há
texto na tela). Não vale dormindo nem Distraído. Nem todo herói tem: ela será
desbloqueada na **Mastery Tree** (Bloqueio com Escudo, do Paladin, com escudo
em mãos). Alguns monstros a têm como **técnica ativa com duração** (Postura de
Guarda: status Guarda por 120 s), como Grosk Dente-Quebrado (o chefe hobgoblin) abaixo de metade do HP.

**Identificar** (técnica, alvo único, 0 MP; toda classe já a tem liberada, só nível 1, sem custo de pontos) e
**Sentido Sobrenatural** (magia, todos os inimigos, **10 MP por alvo**; ainda
sem quem aprenda) revelam os **atributos**, as fraquezas, resistências e
imunidades do alvo: ele ganha o status **Analisado** até o fim da batalha. Sem
isso, nem o jogador nem os Gambits sabem nada disso de um inimigo (só o HP e
os status, que aparecem na tela). Um inimigo Analisado mostra embaixo do avatar
o **elemento** (o ícone na cor dele, com o nível de 1 a 4 no cantinho) e o
**tamanho** (três barras subindo, acesas até o dele).

**Prévia no alvo:** enquanto o jogador mira (cursor num alvo), aparece sobre
o alvo o que a ação faria: faixa de dano `59~80` (com a chance de acerto de um
golpe físico), o HP ao reviver ou a chance de um status; cura não mostra
número (é sorteada). Em
aliados aparece sempre; num inimigo, **só se ele estiver Analisado** (dano,
acerto e chance de status dependem dos atributos dele). O servidor calcula
com os atributos dos dois lados, barreiras, Distraído e afinidades. Crítico e
Guarda ficam de fora (são sorte). Os Gambits, sem a análise, julgam como se o
inimigo não tivesse defesa, esquiva nem afinidade. A janela
**Descrição** mostra só os números fixos: cura de itens, MP de éter, % de HP
ao reviver, duração dos status, e "MP × alvo" quando o custo é por alvo.

**Não existe fuga:** toda batalha vai até a vitória ou a derrota.

**Item esgotado:** durante a batalha ele continua na lista do comando Item com
`×0` (desabilitado), como aviso de que acabou. Ao salvar o inventário depois da
batalha, itens com 0 saem da lista e não aparecem na próxima.

Não existe Limit (ver `docs/decisions/0003-no-limit-technic-command.md`); um
golpe especial próprio fica para desenhar depois.

### Atributos

**Modelo do FF7**, que já foi desenhado para ATB e turnos. Atributos **não**
entram na Mastery Tree.

| Atributo primário (1–255) | Alimenta |
| --- | --- |
| Strength | Attack corpo a corpo (×2,3) e à distância (×0,86); força do crítico |
| Dexterity | Precisão (1 por ponto); Attack à distância (×2,3: arco, besta, zarabatana, arremesso) e corpo a corpo (×0,86) |
| Agility | Velocidade da ATB, Esquiva (1 por ponto) |
| Vitality | Defense = Vitality / 2 + armadura × 2; max HP; HP recebido de itens |
| Magic | Magic Attack (×1,08); o secundário do ataque básico elemental (×0,86); força de cura e do eco; Veneno e Queimadura |
| Spirit | Magic Defense = Spirit / 2 + armadura × 2; Magic Attack (×0,5); max MP; MP recebido de itens |
| Luck | Chance de crítico e de eco, resistência a status, Precisão e Esquiva (0,25 por ponto), esquiva perfeita (0,04% por ponto) |

- **HP e MP** vêm da classe, do nível e do atributo (Vitality ou Spirit),
  ver "HP e MP por classe" abaixo. Não são pontos para distribuir. **Sem
  teto** de HP nem de MP, para heróis e monstros: um tanque passa de 10 mil
  de HP e aguenta um golpe de 9999 (o teto vale **por golpe e por cura**).
- **Itens recebidos:** poções de vida curam **+1,5% a cada 5 de Vitality** de
  quem recebe; as de mana, +1,5% a cada 5 de Spirit (+76,5% em 255). Quem decide é quem
  recebe; o bônus do Alchemist, de quem usa, multiplica por cima.
- **Atributo secundário:** uma habilidade pode ter um atributo que a
  fortalece, além do da fórmula: **+1% a cada 5 pontos** (+51% em 255) no que
  ela declarar (dano, cura, chance ou duração do status). Um só por
  habilidade; qualquer atributo serve (Strength num golpe de cajado, Magic
  numa espada encantada, Vitality no Golpe de Escudo). A wiki mostra o
  secundário de cada ação.
- **Monstros** são escritos com os números finais (o HP do conteúdo já é o
  HP); a regra de Vitality e Spirit monta o HP e o MP dos heróis.
- **Crescimento:**
  - **Curva automática da classe:** todo nível, a classe sobe os atributos
    sozinha, sem gastar pontos. No nível 99 a soma é **500** em toda classe,
    em torno de **100/100/75/75/60/50/40**; cada classe decide onde cai o 100 e
    onde cai o 40.
  - **Pontos para distribuir:** iguais dentro de cada faixa de 10 níveis,
    `15 × faixa + 8` (8 por nível do 1 ao 10, 23 do 11 ao 20, … 143 do 91 ao
    99); ~7.400 no total. Os pontos crescem com o nível porque o custo também
    cresce, e assim o atributo sobe mais ou menos no mesmo ritmo do começo ao
    fim.
  - **Custo crescente** (estilo Ragnarok Online): subir de `v` para `v + 1`
    custa `1 + ⌊v / 10⌋` pontos (2 perto de 10, 26 perto de 255).
  - **O que cabe no 99:** 2 atributos no máximo (255), ~50% do espaço que
    sobra num terceiro e ~12% nos outros (~7.500 pontos). 3 no máximo não
    cabem (~8.700).
  - **Build equilibrado:** todos os 7 em ~160 (161/161/161/161/160/160/160).
    Soma ~1.124 contra ~1.000 do típico, mas sem nenhum pico. Conferir no bot:
    se o equilibrado vencer o especialista em quase tudo, o custo sobe mais
    rápido entre 100 e 200.
  - **Heróis da história** não distribuem: cada classe tem uma **distribuição
    da história**, que leva o herói ao build típico no 99. É a mesma da opção
    **crescer como na história** dos Personagens Online.
  - **HP e MP por classe** (`classes.json`, `progression::max_of`):

    ```
    HP = base + nível_c × Nível^1,385 + Vitality × 20 × multiplicador
    MP = base + nível_c × Nível^1,385 + Spirit × 2 × multiplicador
    ```

    O nível pesa pouco no começo e mais no fim; o atributo faz a diferença
    entre as classes. Os multiplicadores foram calibrados como se toda classe
    tivesse 255 no atributo (multiplayer: um Mage pode pôr tudo em
    Vitality), com o Paladin abaixo de 20 mil e o Mage acima de 10 mil:

    | Classe | HP: base / nível / mult. | HP no 99 (Vit 255) | MP: base / nível / mult. | MP no 99 (Spi 255) |
    | --- | --- | --- | --- | --- |
    | Paladin | 300 / 10,50 / 1,70 | 15.067 | 17 / 0,96 / 1,13 | ~1.150 |
    | Warrior | 264 / 10,25 / 1,55 | 14.121 | 10 / 0,91 / 1,00 | ~1.050 |
    | Monk | 227 / 9,99 / 1,45 | 13.424 | 13 / 0,93 / 1,06 | ~1.090 |
    | Assassin | 191 / 9,74 / 1,38 | 12.883 | 11 / 0,92 / 1,03 | ~1.070 |
    | Alchemist | 167 / 9,57 / 1,32 | 12.454 | 20 / 0,98 / 1,19 | ~1.190 |
    | Archer | 200 / 12,00 / 1,26 | 13.594 | 15 / 0,94 / 1,10 | ~1.120 |
    | Priest | 130 / 9,31 / 1,18 | 11.556 | 24 / 1,01 / 1,29 | ~1.270 |
    | Shaman | 118 / 9,23 / 1,12 | 11.188 | 26 / 1,02 / 1,32 | ~1.300 |
    | Mage | 160 / 12,00 / 1,00 | 12.228 | 30 / 1,05 / 1,40 | ~1.350 |

    Com o crescimento da história (HP): Warrior 584 no 1, 2.135 no 16,
    ~7.000 no 50; Mage ~270, 1.018, ~3.650. Linha de frente ~2,1× o mago do
    nível 16 em diante (à distância é menos atacado). Archer e Mage têm a
    parte do nível maior que a dos tanques (ADR 0071): a Defesa deles corta
    menos, e o HP efetivo contra golpes físicos fica em ~40–47% (Archer) e
    ~28% (Mage) do Warrior, ~71% do Mage contra magia. Os NPCs Guard e
    Soldier usam números de Warrior (o Guard um pouco acima).
- **Golpes dos monstros:** cada monstro comum tem de 2 a 4 golpes do seu
  tema, além do ataque, para que cada luta tenha cara própria: o goblin joga
  terra nos olhos, o morcego cega com um guincho, o rato morde sujo e
  envenena, o troll se regenera ferido (Sangue de Troll, uma vez, ~20%) e
  esmurra o chão, a gosma gruda e deixa lento, o crocodilo varre com a
  cauda, o sapo coaxa e silencia, o javali atropela e atordoa, o gavião
  alça voo (15 s fora do alcance do corpo a corpo) e mergulha, o abutre
  persegue o mais ferido. Os golpes especiais vêm em ciclos ("a cada 2–3
  ações", nos comuns) ou uma vez, quando o monstro está ferido; o ataque
  básico continua o mais comum. Cada comum tem um **golpe de abertura** (o
  seu truque): em **50%** das batalhas é a primeira ação dele (`opening`,
  sorteado quando entra na luta; nunca 100%, para a luta não se repetir),
  porque a maioria dos comuns age só umas 2 vezes antes de cair. Elites e Minibosses têm o seu golpe em área e o seu truque
  (a Matriarca chama o bando, a Mãe-Sarna a ninhada, a Harpia Crista-de-
  Tempestade chama raios, a Serpe do Lodo se enrola e atordoa).
- **Monstros por regra** (`content/world/monsters.json`; os números de cada
  um saem dela, conferida no bot e nos cenários `sandbox/ch1-*`). A
  referência é o herói da linha de frente (Warrior com o equipamento da loja
  e alguns comuns) **no nível em que a party enfrenta o monstro**, não o
  nível do monstro:
  - **Golpe comum:** o ataque básico tira ~9% do HP desse herói depois da
    Defesa (6,5% no começo, quando o Tauryen luta sozinho; 11% a partir do
    nível ~9). As técnicas somam o Poder delas por cima. A arma natural (Atk)
    é o que falta aos atributos do monstro para chegar lá.
  - **Magia:** a magia mais forte de alvo único tira ~12% do HP (chefes:
    ~33%), depois da Defesa Mágica; o M.Atk natural fecha a conta.
  - **HP:** o número de golpes de um herói da mesma referência para derrubar:
    ~3 (Pequeno ×0,75, Grande ×1,45; casca dura ×1,1~1,2), escalado pelo
    tamanho da party do momento (1,3 herói no começo, 2 até o nível 9, 3
    depois) e +20% do nível 9 em diante. Os chefes têm o seu: Grosk ~7,5
    golpes, Lich Ferido ~34 com o HP com que começa ferido (party de quatro com convidados; o máximo é o de um Elite do nível dele), Harpia
    Prateada e Elemental da Água ~30 e ~17 (o Elemental é imune a ataque
    comum e bate ~30% com a Torrente).
  - **Defesa por perfil:** blindados (Caranguejo-de-Pedra, Gárgula, Lagarto,
    Crocodilo, Esqueleto…) ganham armadura física e quase nada de mágica;
    místicos (gosmas, Espírito do Vendaval, elementais, o Lich, o Xamã) o contrário.
    Quem bate com magia neles rende mais, e vice-versa.
  - **MP:** cinco usos da habilidade mais cara (no mínimo 10).
  - **Raça:** todo monstro tem uma (o `content-check` exige); o herói é
    Humanoide. Equipamentos podem bater mais ou defender mais contra uma raça.
    15 raças: Humanoide (heróis, saqueadores, goblins, anões, orcs, trolls,
    ciclopes…), Fera, Fera Alada (aves, harpias, morcegos), Réptil, Aquático,
    Inseto, Planta, Amorfo (gosmas, lodos), Morto-vivo, Espírito, Demônio,
    Celestial, Dragão, Elemental, Constructo (`engine::Race`).
  - **EXP:** o dobro da que a curva de níveis pedia de início, para a
    história seguir sem farmar muito antes dos chefes (vale para a EXP de
    base e a de Mastery, que é a mesma quantia).
  - **Resultado (bot, 8 seeds):** o arco termina em todas; 0 a 5 derrotas
    por campanha (o bot só compra poções leves); ~70 a 115 batalhas e ~21 a
    51 min de batalha; termina no nível 16–18.
- **Sources** (itens que dão +1 permanente num atributo, como no FF7): só no
  **late game, depois do nível 99**, e com **limite** por atributo e total,
  calculado para não repetir o "farm até 255 em tudo" do FF7. É uma atividade a
  mais para o fim do jogo.

### Dano

Em aritmética inteira:

```
Attack                = principal × 2,3 + secundário × 0,86 + Nível × 1,95 + Atk da arma × 2,6
                        físico perto: Strength + Dexterity; longe: Dexterity + Strength
Attack elemental      = principal × 2,3 + Magic × 0,86 + Nível × 1,95 + M.Atk da arma × 2,6
                        (só o ataque básico com elemento: arma encantada, munição, chakra)
Magic Attack          = Magic × 1,08 + Spirit × 0,5 + Nível × 1,2 + M.Atk da arma × 1,35
dano     = Attack × (1 + Poder / 10) × (1 − redução da Defesa)
         × variação 85%..115% × elemento × crítico
         × (1 − cada proteção, aura, juramento, Arcane Barrier)
final    = dano × 150% se o alvo está Distraído   (aplicado por último)
         → limitado a 9999
```

**De onde vem o Attack:** ~10% do nível, 35–40% dos atributos e 50–55% da
arma, para uma arma comum no meio da sua faixa de nível (na faixa 1 a arma
pesa mais, ~64%; no 99 também, porque os atributos travam em 255). Toda arma
tem **Atk** (ataque básico neutro e técnicas) e **M.Atk** (ataque básico
elemental e magias), nem que um deles seja pequeno: isso abre builds
híbridos. No ataque básico elemental, **Magic entra no lugar do atributo
secundário** e o M.Atk no lugar do Atk: Warrior, Archer e Monk seguem batendo
com a própria força, e quem investe em Magic ganha um pouco mais no
elemento. O Magic Attack fica em ~0,56 do Attack de uma arma da mesma faixa;
as magias compensam com mais Poder.

Os **monstros** usam as mesmas fórmulas: a "arma" deles é **natural**
(garras, presas, o foco de um conjurador), com Atk e M.Atk escritos em
`weaponAttack` e `weaponMagicAttack` (ver Monstros por regra). A cura, o
Veneno e a Queimadura não usam o Attack.

- **Poder:** quanto a ação multiplica o Attack: cada ponto soma 10% (Ataque
  básico 0 = o Attack; Golpe Pesado 10 = ×2; Golpe Devastador 35 = ×4,5;
  Fire Bolt 10 = ×2; Raio 20 = ×3). Vale igual em qualquer nível. Cada
  habilidade de dano tem um **papel**, e o papel dá a faixa de Poder do
  nível 1:

  | Papel | Poder | Exemplos |
  | --- | --- | --- |
  | Golpe básico da árvore | 10 | Golpe Pesado, Disparo Preciso (+15% de crítico), Corte Elemental, Lâmina Sagrada, as magias "bolt" |
  | Com efeito forte (status, debuff) | 5–8 | Quebra-Armadura, Desarmar, Golpe de Escudo, Torrente, Tremor |
  | Especialista (uma regra própria) | 8–14 | Golpe Certeiro (nunca erra), Golpe Rachador e Flecha Perfurante (ignoram Defesa), Vendaval (barra em 30%), Explosão (+1 vizinho), Lança de Luz (perfura) |
  | Vários golpes (por golpe) | 4–7 | Flecha Dupla, Chuva de Flechas, Rajada Tripla, Ciclone |
  | Pesado | 18–25 | Investida Elemental, Julgamento (+30% contra fraqueza), magias combinadas |
  | Final da árvore | 25–45 | Golpe Devastador, Arte do Mestre, Balestra, Juízo Divino |
  | Dardos (o forte é o status) | 3–5 | todos os dardos |

  Duas habilidades do mesmo tipo (dano num alvo) nunca são iguais: cada uma
  faz algo que a outra não faz.
- **Defesa** (pontos) = **Vitality × peso da classe + Armor × 6**; a
  **Defesa Mágica** = **Spirit × peso + Resistance × 6**. Armor e
  Resistance são a soma das peças (`defense` e `magicDefense`), e cada tipo
  de armadura pende para um lado. Pesos (`classes.json`, `defense`):

  | Classe | Vitality | Spirit |
  | --- | --- | --- |
  | Warrior | 1,75 | 1,5 |
  | Archer | 1,5 | 1,5 |
  | Paladin | 2,0 | 1,75 |
  | Mage | 1,5 | 2,0 |
  | Monstros | 1,5 | 1,5 |

  Passivas e buffs (Pele de Ferro, Fortaleza, Grito Firme, Martírio) somam %
  aos pontos; Break e Queimadura tiram.
- **Redução da Defesa** (física e mágica, a mesma curva): **0,25% por
  ponto até 100** (25%), **0,18% até 200** (43%), **0,12% até 300** (55%) e
  **0,07% por ponto acima**, até o teto de **90% em 800**.
- **Reduções multiplicam, nunca somam** (ADR 0066): depois da Defesa, cada
  redução tira a sua parte do que sobrou — equipamento (proteção contra
  raça, distância, elemento), habilidade (as mesmas vindas de passivas, a
  Aura de Proteção), buff (Juramento Inquebrável, Arcane Barrier) e, no fim,
  Guard e Barrier/Magic Barrier (50%). 800 de Defesa (10%) com Barrier =
  **5%**; duas proteções de 50% deixam 25%. Nenhuma fonte sozinha passa de
  90%, e todo golpe que acerta tira ao menos 1.
- **Variação:** cada golpe sorteia entre **85% e 115%** do resultado da
  fórmula, então a faixa cresce com o dano (70 → 59~80; 700 → 595~805).
  Cura não varia.
- **Elemento:** pela tabela elemental (abaixo, "Elementos").
- **Ordem:** o dano é calculado por inteiro (incluindo elemento e crítico) e,
  **por último**, recebe o multiplicador de 150% do Distraído. Os dois se
  acumulam de forma multiplicativa: crítico base 130% × Distraído 150% =
  **195%**. O teto de 9999 vale sobre o resultado final.
- **Crítico (golpes físicos):** dano base 130%, **+1% a cada 10 de Strength**
  (155% em 255), mais equipamento (e, no futuro, talvez cartas). Chance a
  partir de Luck, nível do atacante contra o do alvo, e bônus da arma; fontes
  de crítico em equipamento têm teto (sem empilhar como o Luck Plus do FF7).
- **Eco (o crítico das magias):** com **metade da chance de crítico**, a magia
  se repete de graça (sem MP), com **50% do dano ou da cura** (+1% a cada 10
  de Magic, 75% em 255), no **mesmo número de alvos**, sorteados entre os
  alvos válidos do lado em que ela foi lançada (dano e status hostis em
  inimigos, cura e buffs em aliados). Só repete alvo se a magia já permitir.
  Um eco não gera outro. Só ecoam dano, cura e status (reviver, invocar e
  devorar, não). Vale para monstros; fica fora da prévia e dos Gambits, como
  o crítico. Na tela: "Eco!" sobre quem lançou.
- **Vários números no mesmo alvo** numa ação (eco, combo, golpes múltiplos)
  aparecem **um depois do outro**, a 500 ms, nunca empilhados; a partir do
  segundo golpe, acima deles, em amarelo, o **combo** cresce junto: "2x COMBO
  167", "3x COMBO 240"…
- **Cura:** `Poder × 22 + (Nível + Magic) × 6`, sem defesa.
- **Precisão e Esquiva** (ADR 0067, 0070): todo herói e monstro tem **100 de
  Precisão e 100 de Esquiva nativas**, que somam antes de tudo (os 100 de
  Precisão também passam pelo acerto da arma); **1 de Dexterity = 1 de Precisão**, **1
  de Agility = 1 de Esquiva**, e **1 de Luck = 0,25 de cada**. Equipamento
  (efeito `precision`/`evasion`; armaduras de couro e escudos leves dão
  Esquiva), maestrias de arma (+4 a +20 de Precisão), Olho de Águia
  (Precisão) e Passo Leve (Esquiva) somam pontos. A Precisão total é
  multiplicada pelo **acerto base do tipo de arma** (tabela das armas: 85% a
  110%). Cegueira tira **25%** da Precisão. Os monstros têm Precisão
  natural de **0,4 × nível** (o que o herói tira das peças e maestrias) e
  Esquiva natural de **0,2 × nível** (a Agility deles já segue a dos heróis,
  que investem mais nela que em Dexterity), nos dados de cada um.
- **Acerto (ataques físicos):** com d = Precisão − Esquiva do alvo:
  **92%** com d = 0; **+0,1% por ponto** acima (100% em d = +80); **−0,4% por
  ponto** abaixo, até o piso de **50%** (d = −105). Alvo **Distraído,
  dormindo, atordoado ou congelado não esquiva**. O crítico só é sorteado
  depois do acerto; ataques em área sorteiam por alvo.
- **Esquiva perfeita:** um segundo sorteio, só quando o golpe acertou, contra
  golpes e **magias de dano** de inimigos: **Luck × 0,04%** (12% em 300) +
  **1% a cada 4 pontos** de equipamento (`perfectDodge`, raríssimo), até
  **25%**. Alvo que não pode se mover não esquiva. Na tela: "Esquiva
  perfeita".
- **Magias de dano só são evitadas pela esquiva perfeita; cura e itens sempre
  acertam.**
- **Status hostis:** `precisão do status − Luck do alvo / 4`, entre **5% e
  100%**. Imunidade é absoluta e separada. Status benéficos em aliados sempre
  funcionam.
- **Na tela:**
  - **Miss**: ataque físico errou.
  - **Esquiva perfeita**: o alvo desviou de um golpe ou magia que acertaria.
  - **Weak** / **Resist**: o elemento aumentou ou diminuiu o dano. Aparece depois do número.
  - **Immune**: dano anulado. Só o texto, sem número, na cor do elemento.
  - **Resist Veneno** / **Immune Veneno**: status que falhou pela Luck ou por imunidade.
  - O **nome do status aplicado**.
  - Status aparecem sempre depois do dano, nunca junto.
  - Esses são os únicos textos sobre o avatar. Os números aparecem na hora; um texto espera
  o número do mesmo golpe e os textos anteriores daquele combatente saírem, e
  vários textos entram **em fila**, um de cada vez.
- **Teto de dano: 9999.** Calibrado para que **mesmo com crítico** seja
  praticamente impossível um personagem chegar a 9999 num monstro. Chefes de
  raid e monstros muito fortes **podem** causar 9999.
- **Barrier / Magic Barrier:** reduzem à metade o dano físico / mágico recebido;
  a defesa contra golpes que matariam de uma vez.
- **Bem Descansado** (Well Rested): uma noite na Pousada (300 Kalds por membro
  da party, cura HP e MP). **ATB +50%** (uma Haste, se houver, vale mais),
  por **300 s de batalha**: o tempo só corre em batalha e o que sobra passa
  de uma luta para a outra (`HeroState.well_rested`). Só se pega na cidade e
  custa caro, mas não decide a luta sozinho.
- **PvP (futuro):** redução de dano em % entre jogadores, para que 9999 de HP
  faça sentido.
- Mínimo de 1 de dano. **Tudo em inteiros** (porcentagens em pontos-base, ex.:
  2,5% = 250/10000) para a simulação ser determinística.

### Status

**Status das Mastery Trees** (os 33 entram com as árvores das 4 classes do
capítulo 1; a wiki descreve cada um):
- **Atordoamento:** zera a ATB e a trava por pouco tempo (3 s; até 5 s com
  +efeito).
- **Provocado:** o alvo só ataca quem o provocou, mesmo com outro aliado em
  Cover (15 s).
- **Break:** acumula até 5 vezes e dura até o fim da batalha; −6% de Defense
  por acúmulo (−30% com 5).
- **Veneno** (Poison): a cada **2 s**, **5 + Nível/2 + Magic×3** de quem
  envenenou, sem elemento, sem defesa, sem Barrier. É o oposto da Queimadura:
  pouco dano por vez, por muito tempo (60 s nas habilidades de hoje), e mais
  no total. A Magic pesa igual nos dois (×3), então um ponto dela rende o
  mesmo numa build de Veneno (Archer, Assassino no multiplayer) ou de
  Queimadura. Archer da história × Mage da história:

  | Nível | Veneno por pulso | Veneno em 60 s | Queimadura por pulso | Queimadura em 15 s |
  | --- | --- | --- | --- | --- |
  | 15 | 51 | 1.530 | 359 | 1.795 |
  | 50 | 144 | 4.320 | 726 | 3.630 |
  | 99 | 255 | 7.650 | 1.163 | 5.815 |

  Os monstros que envenenam têm pouca Magic: Víbora 24 por pulso, Gosma
  Ácida 48. Nenhum monstro de nível baixo envenena (só a partir do nível ~14:
  Rato Mutante, Sapo, Víbora, Gosma Ácida): no esgoto, sozinho, o veneno
  pesava demais. O Rato Gigante usa a **Mordida Frenética** (dois golpes de
  ataque básico no mesmo alvo).
- **Sangramento** (Bleeding, virotes, as magias de Vento da Harpia de
  Prata): a fórmula do Veneno com o corpo no lugar da Magia, `5 + Nível / 2
  + 3 × (Força + Destreza) / 2` de quem cortou, a cada 2 s, e a cura
  recebida cai 50%.
- **Dano Verdadeiro** (True Damage): um tipo de dano à parte, fora da
  tabela elemental (nem Neutro nem elemental). Nada o muda: elemento,
  defesa, barreiras, cortes, imunidades e rolagens não contam, e ele nunca
  erra. Hoje só o Sopro Amaldiçoado do Lich (80% do HP atual).
- **Barreira Elemental** (Elemental Barrier): cargas (10) que detêm um
  golpe elemental cada, contra qualquer um do lado de quem a tem: o golpe
  dá 0 de dano, gasta a carga e não traz nada (nem cura um corpo do mesmo
  elemento, nem status). Um golpe de 5 acertos elementais gasta 5; um
  ataque básico elemental (pela arma ou por um buff) também conta. Golpes
  Neutros e Dano Verdadeiro passam. Sem tempo: acaba com a última carga.
- **Frenesi** (Frenzy): cada acúmulo dá +15% de dano físico, até 10
  (+150%); nunca acaba sozinho. Vem da passiva Frenesi: um acúmulo a cada
  aliado que cai.
- **Doença** (Disease, dardos): a resistência a status hostis que vem da
  Luck do alvo some (100%) por 120 s, e até as **imunidades** a status deixam
  de valer (salvo imunidade à própria Doença): o status pega, mas dura só 25%
  do normal (o +efeito do Dardo da Peste sobe isso). Quando o alvo doente cai,
  a Doença passa para um alvo próximo com metade do tempo que restava.
- **Camuflagem** (Archer): os inimigos o escolhem com uma fração da chance
  normal (35% no nível 1, nunca abaixo de 20%), por pouco tempo.
- **Cegueira** (Blind; Clarão Ofuscante do Paladin): a precisão dos ataques
  e das técnicas do alvo cai 25%. Magias não erram (só buffs e
  debuffs de outras classes, no futuro, mudarão isso).
- **Queimadura** (Burn, Lava): a cada 3 s, **200 + Nível×2 + Magic×3** de
  quem aplicou, na força da habilidade (100%; o +efeito da Erupção soma +14%
  e ++efeito +28%), mais a Combustão e os bônus de Fogo (Maestria do Fogo,
  equipamento), de **dano de Fogo**, reduzido pela Magic Defense do alvo como uma
  magia (`× 100 / (100 + Magic Defense)`, já com os −20% da própria
  queimadura) e depois pela tabela de elementos, pela Magic Barrier e pelo
  que corta dano de Fogo (um corpo de Fogo ou Lava nem pega o status), e
  menos Magic Defense, por **15 s** (5
  pulsos). O +efeito da Erupção sobe a queimadura em % (cresce junto com o
  nível e a Magic, ao contrário de um valor fixo); o +dano sobe o golpe da
  magia; a +duração (+3 s, nível 3) e a ++duração (+6 s, nível 5), ao lado do
  +status e do ++status, alongam a queimadura.
- **Congelado** (Freeze, Gelo): a barra ATB para por 20 s; o próximo golpe
  recebido causa o triplo de dano (e quebra o gelo).
- **Eletrificado** (Electrification, Raio): por 60 s, todo golpe recebido
  dispara um golpe de Raio em outro inimigo ao acaso, pela Magic de quem
  aplicou.
- **Elo Sombrio** (Shadow Bind, Sombra): por 60 s, o dano causado num alvo
  preso chega a todos os outros alvos presos com **50%**, e cada golpe
  seguinte da mesma ação passa 10% a menos (50, 40, 30%…). O +efeito da Garra
  das Sombras sobe a porcentagem.
- **Elemento da escola:** um monstro do elemento de uma escola do Mage é imune
  aos status dela (Fogo ou Lava: imune a Queimadura; Água ou Gelo, a
  Congelado; Vento ou Raio, a Eletrificado; Terra ou Sombra, a Elo Sombrio).
- **Dano secundário não dispara efeitos de golpe:** o raio da eletrificação,
  a cópia do Elo Sombrio, a Queimadura, o reflexo do Paladin e o Contra-ataque
  do Warrior não ativam Elo, raio, reflexo nem contra-ataque, e não quebram o
  Congelado. Assim nenhuma reação vira cadeia sem fim.
- **Véu Sagrado** (Paladin): cargas (1 a 4) que bloqueiam, cada uma, o
  próximo status hostil, sem rolar chance; sem duração, acaba com a última
  carga.
- **Ímpeto** (Mage, Corrente Ascendente): cargas (1 a 4), cada uma um turno
  com a ATB enchendo em velocidade dobrada (como Haste). Uma carga só começa
  com a barra vazia (depois do próximo turno do aliado), para nenhuma se
  perder numa barra já meio cheia; a do próprio Mage começa na hora, porque
  a barra dele acabou de zerar. Gasta ao encher a barra; sem duração, acaba
  com a última carga. Não é Haste: o Haste é por tempo e é do Priest;
  os dois não somam (a barra no máximo dobra). O ícone mostra as cargas
  restantes (no Véu também).
- **Aura Elemental** (Mage, uma por escola): enquanto dura, o Mage defende
  com o elemento da aura (resiste a ele e fica fraco ao que o vence), o
  ataque comum sai nesse elemento, e as magias do elemento e do seu par de
  tier 2 (Fogo e Lava, Água e Gelo, Vento e Raio, Terra e Sombra) causam mais
  dano. Uma aura por vez: a nova substitui a anterior.
- **Serenidade** (Prece Serena): recupera uma parte do MP máximo a cada 3 s.
- **Estudado** (Estudar o Inimigo): o alvo recebe mais dano de todos.
- **Marcado** (Marcar Presa): o alvo recebe mais dano à distância (golpes
  físicos que não são corpo a corpo).
- **Brado Firme** (Warrior, na party toda): +Defense e Magic Defense, e
  status hostis pegam menos vezes, na mesma porcentagem.
- **Firmeza** (Sturdiness, chefes e minibosses): quando um status hostil acaba num chefe,
  ele fica imune a esse mesmo status por 30 s. Alguns chefes também resistem
  a certos status de vez.

Veneno (dano fixo a cada 2 s, ver acima), Sono (barra para até levar dano), Silêncio (sem
Magia), **Exausto** (sem Técnica; mesmo funcionamento do Silêncio, com cura
própria), **Berserk** (só ataques comuns em alvos aleatórios, ATB 25% mais
rápida; ver Monk), Haste, Slow, Barrier (dano físico −50%), Magic Barrier (dano mágico
−50%), **Bem Descansado** (ATB +50%; ver acima), Regen, **Guarda** (chance de reduzir à metade cada golpe físico; ver Comandos),
**Distraído** (próximo golpe recebido causa 150% de dano; acaba ao ser
atingido ou com a ATB em 100%; aplicado pela emboscada e, no futuro, por
habilidades — ex.: inimigo psíquico), **Analisado** (ícone de lupa,
contador ∞: atributos e elemento conhecidos até o fim da batalha; continua se o
monstro cair e for ressuscitado, e some se ele virar outra criatura, como o
Zumbi erguido como Esqueleto), **Paralisia** (a barra ATB zera ao pegar e
enche 25% mais devagar, somando com o Slow; cada ação tem 70% de chance de
falhar, −0,2% por ponto de Vitalidade), **Voo** (ações corpo a corpo, como
espadas e garras, não alcançam o alvo; flechas e magia sim).

**Foco** (dano mágico causado +30%).

**Sem Tempo** (Timeless: a Gravidade zerou a Agilidade; a barra ATB congela e a
ação escolhida fica parada no ar, sem poder ser retirada; ainda leva dano e
cura; dura a batalha toda, mesmo depois de cair; a party toda Sem Tempo perde, e
os inimigos todos Sem Tempo é vitória) e **Morte** (Death: a Morte zerou o MP
máximo; cai e não pode ser revivido nesta batalha).

### Elementos

**Tabela elemental** (`crates/engine/src/element.rs`):

| Tier | Elementos | Relações |
| --- | --- | --- |
| 1 | Fogo, Água, Vento, Terra | ciclo: Fogo vence Vento, Vento vence Terra, Terra vence Água, Água vence Fogo |
| 2 | Lava, Gelo, Raio, Sombra, Sagrado, Trevas, Fantasma | Sagrado ↔ Trevas; Fantasma vence Fantasma (ciclo consigo mesmo); Lava, Gelo, Raio e Sombra iguais entre si, e cada um vence o que o parente de tier 1 vence: Lava → Vento (como Fogo), Raio → Terra (como Vento), Sombra → Água (como Terra), Gelo → Fogo (como Água); o elemento de tier 1 não fica imune de volta, só ataca um tier abaixo |
| 3 | Vida, Gravidade, Plasma, Morte | Vida ↔ Morte, Gravidade ↔ Plasma |

**Níveis e elementos:**
- O elemento de quem **defende** tem nível de 1 a 4: o quanto ele é
  desenvolvido, denso (a mana ao redor). Quanto maior o nível, menos sofre do
  que o vence e mais resiste aos tiers abaixo; o nível sempre favorece quem
  defende.
- O **golpe não tem nível**: o elemento da magia, ou o da arma (ataque comum e
  técnicas), entra sempre no nível 1.
- **Quem tem elemento:**
  - Quem não tem elemento é **Neutro**.
  - O elemento do personagem é só de **defesa**. Monstros vão até nível 4; o
    herói defende sempre no nível 1.
  - Ataques de monstros são Neutros; só magias e técnicas com elemento o têm.

**O multiplicador:** uma tabela por nível do alvo, gerada por uma regra. As
relações andam em degraus de 25% e os tiers em degraus de 10%, então qualquer
relação pesa mais que qualquer diferença de tier. Nada **passa de 200%**, para
sobrar espaço aos bônus de equipamento e buff, e o piso de resistência é 50%.

| Relação (golpe → alvo) | Lv 1 | Lv 2 | Lv 3 | Lv 4 |
| --- | --- | --- | --- | --- |
| **Forte** (Fogo → Vento, Lava → Vento, Fantasma → Fantasma) | 200% | 200% | 175% | 150% |
| **Par** (Sagrado ↔ Trevas, Vida ↔ Morte, Gravidade ↔ Plasma) | 200% | 175% | 150% | 150% |
| **Fraqueza menor** (Lava → Morte, Sombra → Vida, Gelo → Plasma, Raio → Gravidade) | 150% | 150% | 125% | 125% |
| Tier acima, 2 degraus (3 → 1) | 140% | 130% | 120% | 120% |
| Tier acima, 1 degrau (2 → 1, 3 → 2) | 120% | 120% | 110% | 110% |
| Mesmo tier, sem relação | 100% | 100% | 100% | 100% |
| Tier abaixo, 1 degrau | 90% | 80% | 70% | 60% |
| Tier abaixo, 2 degraus | 80% | 70% | 60% | 50% |
| Neutro → Neutro | 100% | 75% | 50% | 50% |
| **Fraco** (Fogo → Água) | imune | imune | imune | imune |
| **Mesmo elemento** | absorve 25% | 50% | 75% | 100% |

- A relação manda: forte ≥ par > fraqueza menor ≥ tier acima. Acertar o
  counter sempre rende mais que só ter um tier maior (o Lich, Trevas 3, leva
  150% de Sagrado, 110% de Gravidade e 70% do físico).
- A **fraqueza menor** dá a todo inimigo de tier 3 um counter que os heróis
  (que nunca têm tier 3) alcançam.
- **Alvo Neutro:** todo golpe com elemento entra inteiro (100%). Um golpe
  Neutro causa 100 / 75 / 50 / 50% (Neutro 1 a 4): um Neutro denso, como um
  golem, aguenta o físico e fica exposto à magia. Os heróis defendem no
  nível 1, então levam 100%.
- **Ataque Neutro:** bate como um tier 1 sem relação (90–60% num alvo de tier
  2, 80–50% num de tier 3), para o físico não ser o meta contra chefes.
  - Um alvo **Fantasma é imune a ataques Neutros**: só golpes com elemento o ferem.
- Os bônus de equipamento (+20% em Água) e de buff (Foco) **se somam entre si
  e multiplicam** o valor da tabela.

**Tier 3** é reservado a monstros raros e chefes de fim de história; nem os
heróis o aprendem. Cada golpe com dano faz mais:
- **Vida:** quem ataca recupera 100/200/300/400% do dano causado (pelo nível do elemento de quem ataca), sem o teto de 9999.
- **Gravidade:** tira 1 de Agilidade a cada 120/100/80/60 de dano (pelo nível de quem ataca), acumulando até o fim da batalha; com Agilidade 0, o alvo fica Sem Tempo.
- **Morte:** tira 1 de MP e de MP máximo a cada 60/50/40/30 de dano (pelo nível de quem ataca), até o fim da batalha; com MP máximo 0, o alvo cai com Morte.
- **Plasma:** tenta 1, 2, 3 ou 4 status (pelo nível de quem ataca), sem repetir, entre Veneno, Lentidão, Silêncio e Sono.
  - Cada um tem 50% de chance base, mais (Sorte de quem ataca − Sorte do alvo) / 4.
  - Duram 30 s. A lista é provisória.

**MP:** o MP é a força do espírito. Todo ser tem **pelo menos 1 de MP máximo**;
0 de MP máximo é a morte.

**Fontes de elemento do herói** (equipamentos, técnicas, magias e itens; a
regra entra com o primeiro que existir, coisa rara, de fim de jogo ou de áreas
do Multiplayer):
- Uma fonte dá um elemento, sempre no nível 1; fontes não se acumulam.

**Outros elementos de batalha:**
- Um monstro pode ser **imune a uma categoria de ação**, por exemplo a ataque
  comum; o golpe aparece como "Imune". Hoje nenhum usa.
- Um monstro pode ter **falas na batalha**: alguém da party diz uma frase
  sobre ele uma vez por luta, por enquanto na primeira vez que um golpe que ele
  ignora o acerta. Hoje nenhum usa. A
batalha pausa, a caixa mostra quem fala e a frase, e Z, Enter ou um clique
continuam; só pausa quando o jogador comanda a party. Um monstro
pode **oferecer uma fuga**: ao cair até X% do HP, aparece uma faixa ("É nossa
chance de escapar!") com contagem de N segundos e os botões Fugir (F) /
Continuar (que fecha a oferta no servidor na hora: o monstro sabe que a party
ficou); a batalha segue correndo, e a contagem da fuga tem **relógio
próprio**: corre também quando o Wait pausa a batalha esperando comandos (a
batalha continua parada; só os segundos da fuga andam); fugir encerra a luta sem XP nem drop e
toca o que a história preparou (`on_escape`). Uma ação pode
ter um **segundo efeito** no mesmo alvo (um golpe que também paralisa; uma
barreira física que também protege de magia) e acertar **N inimigos
aleatórios** (ex.: Cross-cutter, 2 alvos).

O Distraído aparece só pelo ícone do status (e, numa emboscada, pela
mensagem na batalha); o retrato não muda.

**Retratos:** cada herói, NPC e monstro tem um retrato em SVG, desenhado num
disco (azul para a party e os NPCs, vermelho para os inimigos), na batalha,
nos cartões do menu, no diálogo e na wiki. Quem ainda não tem desenho mostra
as iniciais do nome.

### IA dos inimigos

Cada inimigo tem uma tabela de regras avaliada quando a barra dele enche:

```ts
// exemplo
[
  { se: "hp < 30%",            faz: "Cura",   alvo: "self" },
  { se: "heroi com Barrier",   faz: "Dispel", alvo: "esse heroi" },
  { peso: 70,                  faz: "Atacar", alvo: "heroi com menos HP" },
  { peso: 30,                  faz: "Fogo",   alvo: "heroi aleatorio" },
]
```

Chefes trocam de tabela por fase de HP (ex.: abaixo de 50% vira mais agressivo).
Uma regra pode valer **uma vez a cada N ações** do monstro (N sorteado numa
faixa, ex.: 4~6, contando desde o início da luta): ela entra na ordem das
regras com condição, então uma sequência que vem antes (como Devorar → Erguer
Morto) nunca é cortada por ela. Regras sobre **aliados caídos** ("um aliado
chamado X caiu pelos heróis", "todos os aliados chamados X caíram") são lidas
de novo **no instante** em que um aliado cai: a reação vira a próxima ação do
monstro, trocando a que ele já anunciava. Uma condição pode juntar várias
(**todas** precisam valer) e pode exigir que o monstro esteja **sozinho**
(nenhum aliado de pé). Uma regra que poria **nele mesmo um status que ele
ainda tem** (Voo da Harpia de Prata ainda ativo, Foco, Haste) é pulada, e vale
a próxima: o monstro nunca gasta a vez renovando o que já tem.

Um monstro pode **chamar reforços**: uma técnica traz uma criatura nova para o
lado dele, sorteada da lista de criaturas da técnica, com HP cheio, enquanto houver menos de N de pé (o próprio
incluído). Ela ocupa o lugar de um aliado caído (a formação não muda) ou um
lugar novo. Uma técnica pode limitar uma criatura a **uma de pé por vez**
(`single`: o Goblin Xamã do Grosk); enquanto ela está de pé, o sorteio a
pula. **Quando quem chamou cai, tudo o que ele chamou ou ergueu cai junto**,
de qualquer monstro (o que veio no começo da luta fica). Cada monstro deixa **Kalds numa faixa sorteada** pelo nível (cerca
de 3,3× a 6,3× o nível; o Carneiro dos Penhascos, nível 23, deixa 76–145;
chefes, 10×). O **MP máximo** dos monstros acompanha o HP: 5% nos brutos, 8%
nos híbridos (Grosk, Harpia de Prata, gosmas), 15% nos conjuradores (Goblin
Xamã, Espírito do Vendaval, Elementais, Lich); o custo das ações só de
monstro subiu na mesma proporção, para o número de usos ficar o mesmo. Assim
a Morte (1 de MP máximo a cada 30–60 de dano) nunca derruba um monstro antes
do HP. Criaturas chamadas **não dão XP, Kalds nem drops**: a recompensa
é a do grupo que começou a luta. Um monstro também pode carregar **itens
próprios** (não os da party), usados pelo script.

**Grosk Dente-Quebrado** (chefe hobgoblin, nível 10, 900 HP, com 2 goblins),
em ordem de prioridade:
1. HP abaixo de 30%: toma **Pílulas de Cura em si mesmo** (+250 HP; carrega
   só uma dose, um consumível que só ele tem). Ao cair, não dá drop comum:
   deixa as **Pílulas de Cura de missão**, o suprimento da guarda de Valcrest
   que Lyra entrega a Garrick no relatório.
2. Abaixo de metade do HP, **uma vez por luta**: **Urro da Horda**, 3 Goblins
   de uma vez (até o limite de 5 de pé).
3. A cada **3ª ação**: **Chamar Reforços**, mais um Goblin (nível 2), um
   Goblin Arqueiro (nível 3) ou um Goblin Xamã (nível 5, só um de pé por
   vez), sorteado, até 5 monstros de pé (ele e mais 4). Sem espaço, tenta de novo na ação seguinte.
4. **Sozinho** (nenhum goblin de pé) e com a regra pronta (intervalo de **5
   ações**): **Varredura Brutal**, cerca de 50 de dano físico em todos os
   heróis.
5. Senão: ataque, Golpe Esmagador e, abaixo de metade do HP, Postura de
   Guarda.

Passivas do Grosk: **Frenesi** (+15% de dano físico a cada goblin que cai,
até 10 acúmulos, para sempre) e **Desamparo** (Forlorn: ATB −50% enquanto
nenhum aliado está de pé). No simulador (300 lutas), com o reforço a cada 4
ações, 15% e 10% deram o mesmo (96% de vitória da party): ele raramente passa
de 2–3 acúmulos. Com o reforço de volta a cada 3 ações, a party vence ~86–90%.

### IA dos heróis: Gambits

Quando a engine joga por um herói (auto-batalha, convidados, simulador), ele
segue uma **lista de Gambits em ordem de prioridade**, como no Final Fantasy
XII: cada linha é **quem** (Inimigo, Aliado, Ele mesmo), **quando** (qualquer
um, HP abaixo de X%, HP a partir de X%, MP abaixo de X%, com/sem status,
nocauteado, fraco a um elemento, o líder inimigo, pelo menos N inimigos de pé,
**o mais resistente** do lado dele — maior HP máximo — ou **qualquer um menos
o mais resistente**, a escolta)
e **o quê** (Atacar, uma magia/técnica que conhece, um item).
Um **convidado escolhe de novo depois de cada ação** que resolve na luta
(como o jogador trocaria um comando): um golpe que deixa um aliado mal é
respondido na hora, com a cura que ele ainda tem. Os heróis do bot do
simulador mantêm a escolha até a vez deles, como antes; os monstros mantêm
a intenção anunciada.

```ts
// exemplo (Arqueira)
[
  { quem: "Aliado", quando: "nocauteado",        faz: "Revival Stone" },
  { quem: "Aliado", quando: "HP < 30%",          faz: "Health Potion" },
  { quem: "Inimigo", quando: "3+ inimigos de pé", faz: "Chuva de Flechas" },
  { quem: "Inimigo", quando: "não o mais resistente", faz: "Tiro Certeiro" },
  { quem: "Inimigo", quando: "HP ≥ 50%",          faz: "Flecha Venenosa" },
  { quem: "Inimigo", quando: "qualquer",          faz: "Tiro Certeiro" },
  { quem: "Inimigo", quando: "qualquer",          faz: "Atacar" },
]
```

- Vale a **primeira** linha que encontra um alvo em que a ação **serve para
  alguma coisa**; nenhuma serve → ataca o inimigo em que o golpe rende mais.
- A engine julga cada tentativa: pula dano contra **imunidade** do elemento,
  status contra **imunidade** ou em quem **já tem**, cura em quem está cheio,
  remédio sem nada para curar, MP/Silêncio insuficientes, item que acabou, e o
  aliado que **outro herói já está ajudando** do mesmo jeito (duas revivências
  no mesmo alvo).
- **Um curandeiro por vez:** enquanto um aliado restaura HP (uma cura no mesmo tick,
  ou a cura planejada de quem age antes, com a barra mais cheia; empate, o de
  menor posição), as linhas de cura dos outros são puladas e eles lutam.
  Reviver não entra nessa regra.
- Entre os alvos que sobram escolhe o de **maior valor esperado**: dano
  esperado (Ataque × Defesa, chance de acerto, **fraqueza 2×, resistência
  0,5×**, barreiras); derrubar vale o golpe inteiro mais ¼ do HP máximo do
  alvo (terminar um inimigo ganha de espalhar golpes), metade em quem está dormindo
  (acorda); cura conta mais quanto menor o HP; status pela chance de pegar
  (Sorte do alvo).
- Cada classe vem com uma **lista padrão** (`gambits` em `classes.json`); o
  herói usa as linhas das ações que já aprendeu.
- **Conjuntos de gambits:** o mesmo gambit não serve para toda luta. O bot da
  campanha guarda conjuntos e escolhe um por luta. Contra um inimigo muito
  mais forte, uma magia tira quase todo o HP, então curar abaixo de 30–40% é
  tarde demais. Nos conjuntos especiais a cura vem cedo: Hi-Potion abaixo de
  60%, Potion abaixo de 70% e Ether abaixo de 40% do MP.
  - **Comum:** os gambits da classe. Vale para monstros comuns.
  - **Chefe** (corrida de dano): **papéis**. O mais resistente (maior HP
    máximo) é o curandeiro; os outros largam as linhas de cura de HP
    (continuam revivendo) e só atacam. Vale para um líder, ou um inimigo 5 ou
    mais níveis acima, como o Elemental da Água. Um curandeiro rendeu mais que
    dois revezando.
  - **Sobrevivência** (aguentar): todos curam cedo, um por vez. Vale para
    vários inimigos 10 ou mais níveis acima, como o Lich com os zumbis.

  O jogador terá o mesmo quando editar gambits. **Futuro:** o jogador edita a
  lista de cada herói (tela de Gambits, salva no save), liberando condições e
  linhas aos poucos.
- Divisão padrão da dupla do capítulo 1: o **Guerreiro** bate no inimigo mais
  resistente (o chefe), a **Arqueira** limpa a escolta (os goblins de Grosk);
  sem escolta de pé, os dois vão no chefe.

### Fim de batalha

- **Vitória:** todos os inimigos caem → XP, gil, drops.
- **Derrota:** todos os heróis caem → volta à última sala de descanso.

---

## 4. Conteúdo e progressão

O MVP tem quatro classes com papéis claros e três regiões do mapa (ver
Campanha: capítulo 1). Todo o conteúdo vive em arquivos de dados (`content/`), não no
código da engine.

### Heróis e Personagens Online

- **Heróis da história (Modo História):** personagens fixos, cada um com a sua
  classe. Os **atributos evoluem sozinhos**, em ritmo fixo conforme a classe;
  os **pontos da Mastery Tree o jogador gasta**. Um NPC da história pode entrar
  na party temporariamente (até 4 membros).
- **Personagens Online (Modo Online):**
  - **Fluxo:** login → tela de **seleção de personagem** (ou de **criação**) →
    jogar. A conta tem **5 slots**.
  - **Criação:** nome e classe; o personagem nasce no nível 1 e no Mastery 0.
  - **Até 3 ao mesmo tempo:** o jogador pode entrar com até 3 personagens e
    montar a party sozinho. Para jogar com outros, escolhe na própria janela da
    party quais dos seus vão; os outros saem sozinhos, e ele controla só os
    que ficaram.
  - A cada nível, o jogador distribui os pontos de atributo (ver Atributos).

**Classes:** **9**, as **mesmas nos dois modos** (nenhuma classe existe só num
modo ou sem herói). Sem evolução nem promoção: a mesma classe do nível 1 /
Mastery 0 ao 99 / 75. Cada classe tem os **seus tipos de arma e de armadura**;
usar equipamento não depende da Mastery Tree. Slots: ver Progressão.

**Classe repetida na party:** proibida na party de 3 ou 4; nas de 6 ou 8, até
**2 da mesma classe**. Evita exploits de revezamento (3 classes de
atordoamento travando um chefe). A conta pode ter vários personagens da mesma
classe; só não na mesma party.

### Mastery Tree

A árvore de habilidades da classe, de cima para baixo e com pré-requisitos,
no estilo da árvore do Ragnarok Online (nome, desenho e números próprios). A
**mesma árvore** vale para o herói da classe e para os Personagens Online dela.

**Pontos:** 1 por nível de Mastery e **+1 de bônus a cada 5 níveis**: 75 + 15 =
**90 pontos**.

**Tudo vem da árvore.** Ninguém aprende habilidade por nível de base. Fora
dela, só o ataque comum e **Identificar** (liberado em toda classe, só nível
1, sem custo).

**Habilidades ativas:** 5 níveis, custando **1/1/2/2/3 pontos** (9 para o
máximo).

| Nível | Custo | Efeito |
| --- | --- | --- |
| 1 | 1 | Libera |
| 2 | 1 | +dano **ou** +efeito |
| 3 | 2 | +1 alvo (e +MP) **ou** +golpe **ou** +crítico/+eco **ou** +status **ou** +duração **ou** −MP |
| 4 | 2 | ++dano **ou** ++efeito |
| 5 | 3 | +1 alvo (e +MP) **ou** ++golpe **ou** ++crítico/++eco **ou** ++status **ou** ++duração **ou** −−MP **ou** +++dano |

**Buffs de cargas** (Véu Sagrado, Ímpeto; e os próximos parecidos) seguem
outro padrão: as cargas não têm duração (acabam com a última), e as escolhas
de carga e alvo ficam juntas, para dividir as mesmas cargas entre mais ou
menos aliados:

| Nível | Custo | Efeito |
| --- | --- | --- |
| 1 | 1 | Libera: 1 carga em 1 aliado |
| 2 | 1 | −MP |
| 3 | 2 | +1 carga **ou** +1 alvo (e +MP) |
| 4 | 2 | −−MP |
| 5 | 3 | +2 cargas **ou** +2 alvos (o dobro do MP do +alvo) |

Dá 4 cargas em 1 aliado, 3 em 2, 2 em 3 ou 1 em 4. O número de cargas fica
no canto inferior direito do ícone do status.

- **Quem escolhe:** onde há "ou", o **jogador escolhe** ao subir o nível, entre
  as opções que a habilidade oferece (uma magia sem efeito secundário não
  oferece +efeito). A escolha fica até o reset.
- **Custo e eficiência:** quem quer só o alvo extra para no nível 3 (4
  pontos). O +alvo rende contra grupos e nada contra um chefe sozinho; o
  ++dano rende em qualquer luta. Cada opção vale o custo no seu contexto.
- **+dano** soma sobre o poder base da habilidade (os passos na linha de dano
  abaixo; um golpe físico com elemento segue a escala com elemento: o
  multiplicador elemental já dá a vantagem). A base varia, a proporção é esta:

  | Poder base 100 | Lv 1 | Lv 2 (+) | Lv 4 (++) | Lv 5 (+++) | Máximo, fraqueza (200%) |
  | --- | --- | --- | --- | --- | --- |
  | Sem elemento | 100 | 133 | 200 | 300 | — |
  | Com elemento | 100 | 113 | 140 | 180 | 360% |

  O elemental vence na fraqueza; o físico, no neutro e contra resistência.
- **+efeito:** a **potência** do efeito (cura, duração do status, força de um
  buff), conforme a habilidade. Não confundir com o +status.
- **+status / ++status** (níveis 3 e 5): mais **chance** de o status da
  habilidade pegar, no lugar do +alvo nas habilidades de alvo único com status.
- **+golpe / ++golpe** (níveis 3 e 5): mais golpes na mesma ação (+1, ou +2),
  com mais MP, no lugar do +alvo nas habilidades de vários disparos.
- **+duração / ++duração** (níveis 3 e 5): o buff em si mesmo dura mais, no
  lugar do +alvo (os buffs do Archer só valem nele mesmo). Num status
  inimigo que causa dano ao longo do tempo (a Queimadura da Erupção), a
  +duração fica ao lado do +status: confiabilidade (chance) contra mais
  pulsos, que só rendem em luta longa. Nos níveis 2 e 4 ela empataria com o
  +efeito (os dois são "mais dano de queimadura", 2–7% de diferença).
- **Linha de dano e de efeito: um passo por ponto.** +dano/+efeito no nível 2
  (1 ponto) dá 1 passo; ++dano/++efeito no nível 4 (2 pontos), 2 passos;
  +++dano no nível 5 (3 pontos), 3 passos. Assim nenhuma escolha fica pior por
  vir mais tarde. Só de dano são 6 passos: o passo é 1/3 da base sem elemento
  (100 → 133 → 200 → 300) e ~13% com elemento (100 → 113 → 140 → 180).
- **Os traços do nível 3 dobram no nível 5** (++status, ++duração, ++crítico
  e ++eco 20%, −−MP): quem pega só o nível 3 ganha 1×, só o nível 5 ganha 2×, os dois
  ganham 3×. Os números de cada traço são **incrementos** sobre o que a
  habilidade já tinha.
- **Chance de status:** a base + o `+status` + o `++status` nunca passa de 100%;
  quando a intenção é não chegar a 100% (atordoar, paralisar), a base é menor.
  Um status que vem junto com dano só rola se o alvo sobreviver ao golpe, e
  o golpe costuma matar; por isso a base dele é generosa: Raio 55%, Golpe de
  Escudo 45%, Golpe Esmagador, Consagração e Torrente 55%, Erupção, Tremor e
  Garra das Sombras 60%; nas de vários alvos ao acaso, Tempestade e Chuva de
  Meteoros 20%, Vulcão 25%, Abismo 35%. O Congelado fica de fora (raro de
  propósito).
- **−MP** tira 1/5 do custo e **−−MP** o dobro: com os dois, a habilidade custa
  40% do original, nunca 0.
- **+crítico / +eco:** no lugar do +alvo, nas habilidades em que mais alvos
  seriam fortes demais (dois golpes, atordoar, o golpe único e pesado): +10%
  de chance de crítico no nível 3 e +20% no 5 (técnicas), ou de eco
  (magias).
- **+MP / −MP:** valor inteiro, próprio de cada habilidade (umas classes
  gastam mais, outras menos).
- **Alvos:** toda habilidade de herói **começa com 1 alvo** (não existe mais
  habilidade de área); cada +alvo soma 1 (nos buffs de cargas, o ++alvo
  soma 2; ver acima). Como os alvos são escolhidos é da
  habilidade: o jogador escolhe todos, os vizinhos do alvo escolhido,
  aleatórios, ou golpes que podem repetir o mesmo alvo.

**Passivas** (Guarda, esquiva…): 5 níveis a **1 ponto cada** (5 para o
máximo), só +efeito. Cada ponto **pesa**: uma passiva de percentual começa em
**16% no nível 1** e sobe **+8% por nível** (16/24/32/40/48%: maestrias de
arma, vigor, pele de ferro, contra-ataque, bloqueio…) ou **+12%** as de passo
maior (16/28/40/52/64%: MP máximo, bônus de status, martírio, canalização…).
As de passo menor (bônus e proteção de elemento, devoção, resolução,
caçador paciente) vão a 16/26/36/46/56%.

**Técnicas e magias de buff** seguem a mesma regra no +efeito: o passo novo
é **2 × o antigo + 4** e o ++efeito dobra o passo; o nível 1 começa em ao
menos 16%. +5% vira **+14%/+28%** (Grito de Batalha, Selo Elemental, Golpe
Demolidor, Mira Firme, Passo Leve, Marcar Presa, Dardo da Praga, Fortaleza,
Arma Sagrada, Escudo Refletor, Redenção, Foco Arcano, as quatro Auras), +10%
vira **+24%/+48%** (Lâmina Ressonante, Ignição) e +3% vira **+10%/+20%**
(Estudar o Inimigo, Grito Firme). Ficam abaixo da regra, para não virar
turno infinito, crítico garantido ou imortalidade: **Investida** (+12%/+24%,
a barra recomeça a no máximo 66%), **Olho de Águia** (16%, +8%/+16%: até 40%
de crítico e 40 de Precisão) e **Juramento Inquebrável** (16%, +8%/+16%: até
40% menos dano). A Oração Serena não muda. Elas também servem de **pré-requisito**.

**Pré-requisitos:** uma habilidade pode exigir várias, cada uma em nível 1, 2
ou 3 (ex.: três habilidades no nível 2). Não é uma linha reta.
- **Leves por padrão:** a segunda fileira da árvore pede nível 1; as
  seguintes, no máximo nível 2. O nível 3 fica para os degraus de uma
  habilidade principal (cerca de 1 em cada 5 pré-requisitos).
- **Hoje:** Warrior 36 habilidades (liberar todas: 79 pontos; maximizar as 3
  principais: 97), Archer 33 (76; 95), Paladin 35 (78; 95), Mage 45 (101;
  126, com 5 caminhos).
- **Caminhos** são as **habilidades principais** da classe, as que a
  destacam; cada uma exige um conjunto de outras.
- O número de habilidades e de caminhos **varia por classe** (um mago com
  vários elementos pode ter 4 caminhos; um paladino, 2): há classes para quem
  quer pensar menos e para quem quer mais complexidade.
- **Regras de orçamento,** checadas pelo `content-check` em cada classe:
  - maximizar **todas** as habilidades principais não cabe nos 90 pontos
    (escolher é o build);
  - com até 3 caminhos, liberar todas as habilidades (no nível mínimo que os
    pré-requisitos pedem) cabe nos 90; com mais, caso a caso.
- **Objetivo:** classes únicas e equilibradas na sua função; nenhuma classe
  superior, obrigatória na party, nem um trio que vença todos os outros.

**Ordem livre:** nenhuma habilidade é comprada; o jogador sobe as que quiser,
na ordem que quiser, dentro dos pré-requisitos e dos pontos. Correr atrás de
uma habilidade muito forte logo cedo é permitido. Se uma delas virar abuso, a
correção é **subir o custo de MP** dela ou pedir também um **nível de Mastery
mínimo** além do pré-requisito de habilidade (essa segunda ainda não existe;
entra quando a primeira habilidade precisar).

**Habilidades de história:** 2 ou 3 por herói, só no Modo História. O herói as
libera num acontecimento marcante da história; são de graça (sem pontos) e só
têm o nível 1.

**Sem voltar atrás:** um nível liberado não pode ser desfeito, só com reset.

**Reset:** três tipos, cada um com o seu preço fixo (não sobe com o uso):
- de **habilidades** (devolve os pontos e as escolhas);
- de **atributos** (Personagens Online; os heróis crescem sozinhos);
- de **ambos**.

Um item especial dá um reset de graça.

**Monstros:** as habilidades deles não têm nível nem seguem o padrão (podem ser
de área, ter qualquer custo); o padrão vale só para os jogadores.

**Validação no servidor:** pontos, pré-requisitos, classe e escolhas de cada
nível.

**Onde fica:** as árvores são dados (`content/world/trees.json`), com os
textos em `locales/*/skills.ftl`. O `content-check` confere o padrão dos 5
níveis, os pré-requisitos (sem ciclo, nível 1 a 3), o MP (o −MP tira 1/5 do
custo e o −−MP o dobro, então nada fica abaixo de 40%) e as regras de
orçamento. A wiki (`/sandbox/wiki/classes`) desenha cada árvore com as setas
de pré-requisito e mostra cada habilidade nível a nível.

**Na batalha:** cada herói luta com a **própria versão** de cada habilidade: a
ação do conteúdo (`content/actions.json`, o nível 1) mais as escolhas de cada
nível que ele subiu. Passivas viram bônus de atributo (HP e MP máximos,
dano e precisão da arma) ou passivas do motor (Contra-ataque, Leitura de
Tamanho, Aura Protetora…). Uma habilidade só aparece se a arma em mãos
servir (arco, besta, zarabatana, escudo, arma com elemento).

**Na campanha:**
- **Mastery EXP:** toda vitória dá também Mastery EXP (a mesma quantia). O
  nível de Mastery vai até 75; a curva é `77 × (m+1)³`. Os pontos de Mastery
  são `m + ⌊m/5⌋` no nível `m`.
- **Janela de Mastery** (botão no topo do jogo): por herói, o nível, a EXP e
  os pontos livres; por habilidade, o nível atual e as escolhas do próximo
  nível, cada uma um botão que gasta os pontos. O que falta (um
  pré-requisito, pontos) aparece no lugar.
- **Instrutores:** um node instrutor **reseta** a árvore de um herói das
  classes dele (500 kalds; todos os pontos voltam). As Lojas de Técnicas e de
  Magias de Valcrest, que eram os instrutores, estão fechadas até serem
  reformuladas: por ora nenhum instrutor está aberto.
- Os heróis que entram com a história já trazem o Mastery deles (Aldren e
  Rain no nível 8 de Mastery, com as habilidades que usam na cena).

**Ideias de balanceamento anotadas (não aplicar por ora):**
- O chefe fica mais resistente a um status a cada vez que o recebe.
- Outras opções genéricas de nível (+precisão, +1 golpe no mesmo alvo), se o
  padrão inicial pedir.

### Classes

Nove classes, as mesmas nos dois modos (ver Heróis e Personagens Online). O
que cada uma usa (nomes internos em inglês):

| Classe | Alcance | Elementos | Foco |
| --- | --- | --- | --- |
| Warrior | Corpo a corpo | Neutro; na **arma**: Fogo, Vento, Terra, Água | Dano físico |
| Archer | À distância | Neutro; na **munição**: Fogo, Vento, Terra, Água | Dano físico |
| Paladin | Corpo a corpo | Neutro, Sagrado | Proteção |
| Mage | À distância | Fogo, Vento, Terra, Água, Lava, Raio, Sombra, Gelo | Dano mágico |
| Priest | À distância | Sagrado | Cura, buffs |
| Shaman | À distância | Terra, Trevas, Fantasma | Debuffs |
| Alchemist | Corpo a corpo e à distância | Fogo, Terra, Água | Itens |
| Assassin | Corpo a corpo | Neutro, Sombra | Debuffs, dano explosivo (burst) |
| Monk | Corpo a corpo | Neutro; no **chakra**: Fogo, Vento, Terra, Água | Combos |

Heróis da história até agora: Tauryen (Warrior), Lyra (Archer), Aldren
(Paladin) e Rain (Mage). Os convidados também são dessas classes: Merrick é
Paladin e Tobin, Warrior (ver Campanha: capítulo 1).

**Alcance:**
- Corpo a corpo não alcança quem está em Voo.
- Com pelo menos 1 corpo a corpo vivo na party, quem é à distância tem menos
  chance de ser escolhido como alvo pelos monstros.
- Em geral, corpo a corpo tem mais HP e defesa; à distância, mais MP e
  resistência.

**Como cada classe escolhe o elemento:**
- **Warrior, antes da batalha:** espadas **encantadas** com elemento, que só o
  Warrior usa (outras classes podem usar espadas comuns). Não gastam MP e
  mudam o elemento do ataque comum e das técnicas neutras ou elementais.
- **Archer, antes e durante a batalha:**
  - a munição combina com a arma: flechas com arco, virotes com besta,
    dardos com zarabatana;
  - é infinita;
  - pode ser trocada durante a batalha pelo comando Item (a arma não).
- **Monk, durante a batalha:**
  - cada elemento de **chakra** é uma técnica: gasta MP para ativar e drena um
    pouco por segundo enquanto ativa (120 s, ou até o MP acabar);
  - muda o elemento do ataque comum e das técnicas neutras ou elementais;
  - uma técnica finalizadora de combo encerra o chakra mais cedo e é
    pré-requisito dos chakras.

**Monk, combos:**
- As técnicas formam uma sequência: cada uma usada logo depois da anterior
  dá o bônus da seguinte, escrito na descrição. Não é obrigatório usar em
  ordem; qualquer outra ação no meio corta o combo, e o bônus não vale.
- Certas técnicas deixam marcas (stacks) no monstro que fortalecem certas
  habilidades.
- É a única classe que se põe em **Berserk**, com uma técnica, por 30 s:
  - perde o controle do personagem, que só ataca alvos aleatórios;
  - a ATB enche 25% mais rápido, e isso acumula com Haste.

**Warrior:** "bom para qualquer batalha e qualquer party": tem uma resposta
para cada tipo de inimigo.
- **Golpe Rachador** (ignora parte da Defense) contra os blindados; **Corte
  Etéreo** (acerta a menor entre Defense e Magic Defense) contra os místicos;
  **Derrubar** (alcança quem voa e tira o Voo) contra as Feras Aladas;
  **Varredura** (todos os inimigos, golpe fraco) contra grupos; **Quebra-
  Encanto** (golpe que tira um buff) contra chefes com Foco ou Barreira.
- Para a party: **Estudar o Inimigo** (o alvo recebe mais dano de todos) e
  **Brado Firme** (+Defense e resistência a status em todos).
- **Segundo Fôlego** (passiva): recupera HP ao derrubar um inimigo.

**Archer:**
- Versatilidade em tempo real sem MP: a munição troca o elemento no meio da
  batalha, e munição é mais fácil de conseguir que os drops do Warrior. Mais
  frágil que o Warrior (HP e equipamento de menos defesa) e com pouca saída
  para as penalidades de tamanho; quase nunca erra (Dexterity).
- **Cada arma é um tipo de Archer**, e as técnicas de cada caminho só
  funcionam com a sua arma; os buffs (só nele mesmo, temporários) valem com
  qualquer arma. Poucas passivas, mais buffs.
  - **Arco:** flechas com elemento; vários alvos, dano médio.
  - **Besta:** dano alto e disparos simultâneos. Virotes **não** têm
    elemento; podem causar **Sangramento**.
  - **Zarabatana:** muitos status, dano baixo, alvo único. Dardos **não** têm
    elemento; podem causar **Doença**.
- **Curva automática:** Dex 100, Agi 100, Luk 75, Str 75, Spi 60, Vit 50,
  Mag 40.
- **Recarga Rápida** acelera a barra no máximo 52% (16% no nível 1, +12% no +efeito do 2 e +24% no ++efeito do 4).
- **Flecha Rastreadora** (arco: não erra, ignora Guarda e Barreira),
  **Marcar Presa** (qualquer arma: o alvo recebe mais dano à distância, de
  todos), **Virote Atordoante** (besta), **Dardo Corrosivo** (zarabatana:
  soma Break) e **Olhar Atento** (passiva: +crítico com qualquer arma).

**Paladin:**
- O **tanque principal** da party; dano em segundo plano, baixo fora do
  elemento Trevas. O diferencial: **magias Sagradas**, o counter direto de
  Trevas, onde ele causa dano alto.
- Só usa **espada ou maça de uma mão**, com armaduras pesadas e escudos
  poderosos (os melhores do fim do jogo só ele equipa).
- **Cobrir** atrai os golpes de alvo único mirados nos aliados.
- **Redenção:** buff num aliado (alvo único, nunca no próprio Paladin, não
  acumula). O aliado continua sendo alvo e recebendo golpes, mas **todo o dano
  dele vai para o Paladin**, calculado pela defesa do aliado (então o Paladin
  costuma receber mais). É a saída contra golpes em área que passam pelo
  Cobrir.
- **Escudo Refletor:** devolve parte do dano recebido a quem atacou, sempre
  como dano **Neutro** (mesmo que o golpe recebido tivesse elemento).
- **Égide:** buff sem duração, que drena MP a cada poucos segundos e não pode
  ser desligado (só acaba sem MP ou ao salvar o Paladin). Um golpe mortal o
  deixa com 1 HP e consome o buff; se a ação tiver vários golpes, os
  seguintes causam 0. Cada vez que salva, o Paladin perde **40% do MP máximo
  inicial** até o fim da batalha: salva no máximo 2 vezes, e a terceira
  zeraria o MP máximo (Morte). Cada salvamento também deixa menos MP para o
  resto da luta.
- **Cura forte só nele mesmo**; num aliado, só uma cura fraca, de último
  recurso.
- Diferente do Priest (Barrier, Magic Barrier), ele sobe **Vitality e Spirit
  da party** temporariamente, até acima de 255.
- Passivas de **mais cura recebida** e **menos chance de status hostil**.
- **Escudo Refletor** só reflete golpes **mirados no Paladin**; o dano que
  chega pela Redenção não volta (senão a Redenção viraria a melhor build).
- **Bênção** sobe Vitality e Spirit de verdade: tudo o que esses atributos
  fazem sobe junto (defesas, HP e MP máximos, itens). Quando o HP ou o MP
  máximo muda por causa dela, o HP e o MP atuais não mudam.
- Contra Trevas: **Flagelo das Trevas** (passiva, +dano em inimigos de Trevas)
  além das magias Sagradas; e o **Clarão Ofuscante** (magia que cega).
- **Sustento de HP e MP da party:** **Purificação** (tira os status hostis
  de um aliado, menos Break e Morte, e cura um pouco), **Bálsamo** (cura média
  em todos), **Luz Restauradora** (Regen em todos), **Prece Serena** (a party
  recupera MP aos poucos), **Meditação** (recupera MP, perde a vez) e
  **Lâmina Piedosa** (passiva: os golpes drenam HP). O Priest continua o
  curandeiro principal (curas fortes em aliados, Barrier, Haste).
- **Véu Sagrado:** buff com **cargas** que bloqueiam 100% do próximo status
  hostil, sem duração. Segue o padrão dos buffs de cargas: 4 cargas em 1
  aliado, 3 em 2, 2 em 3 ou 1 em 4.
- Paladin + Priest é uma dupla quase imbatível; o custo é o dano baixo, que
  pede classes de dano na party.
- **Curva automática:** Vit 100, Spi 100, Luk 75, Mag 75, Agi 60, Dex 50,
  Str 40.

**Mage:**
- O **maior dano elemental** da party e a classe com **mais habilidades** (a
  de maior planejamento de build): usa todos os elementos de tier 1 e 2, menos
  Sagrado, Trevas e Fantasma. À distância, o **menor HP** de todas; compensa
  com dano elemental alto, vários alvos e golpes seguidos.
- **5 caminhos:** Fogo e Lava, Água e Gelo, Vento e Raio, Terra e Sombra, e
  Arcano. Cada elemento de tier 2 exige o seu tier 1 no nível 3 **e** o nível 1
  de um segundo elemento (Lava pede Terra, Gelo pede Vento, Raio pede Fogo,
  Sombra pede Água).
- **Não dá para aprender tudo:** custa 101 pontos (de 90). Uma escola inteira
  custa 56; a principal de cada escola, com o que pede, ~40.
- **MP imenso**, mais **Dreno de Mana** para não depender só de éter. Contra
  chefes, o dreno tira metade, e a Firmeza vale: um chefe recém-drenado
  resiste a outro dreno por 30 s.
- **Papel de cada escola:** Fogo e Lava, dano bruto (Explosão mais forte);
  Água e Gelo, controle (Torrente deixa lento); Vento e Raio, vários alvos
  (Ciclone com 3 golpes desde o nível 1); Terra e Sombra, enfraquecer (Tremor
  soma Break).
- **Barreira Arcana:** −50% de dano recebido por 120 s, só nele mesmo,
  drenando MP enquanto dura.
- **Amplificação** (Foco Arcano) e **suporte mágico** à party (Elevar a
  Mente: +Magic num aliado; Transferir Mana).
- **Chuva de Meteoros:** 7 a 10 meteoros Neutros em inimigos ao acaso, com
  chance de atordoar por pouco tempo.
- **Curva automática:** Mag 100, Spi 100, Agi 75, Luk 75, Dex 60, Vit 50,
  Str 40.
- **Congelado** é raro de propósito (25% de base, até 55%): o triplo de dano é
  forte.
- **Sono e Silêncio**, que já existem no jogo, ficam fora do Mage (são do
  Shaman). Haste é do Priest; o Mage tem pelo Vento o Ímpeto (Corrente
  Ascendente), velocidade em cargas, com as mesmas escolhas do Véu Sagrado:
  4 cargas em 1 aliado, 3 em 2, 2 em 3 ou 1 em 4.
- **Auras elementais** (Aura Ígnea, das Marés, dos Ventos, Telúrica): buff
  só no Mage, uma por vez; troca o elemento dele (defesa e ataque comum) e
  aumenta o dano das magias do elemento e do par de tier 2. O preço é a
  fraqueza do novo elemento.
- **Uma magia de apoio por escola:** Incendiar (Fogo: num alvo queimando,
  acaba com a Queimadura e soma ao golpe o dano que ela ainda causaria
  pelos pulsos que faltam, calculado como cada pulso, tudo num número só:
  100% no nível 1, +10% no +efeito do 2 e +20% no ++efeito do 4, até 130%;
  não aumenta o dano total da Queimadura, adianta, e o 30% a mais é o
  ganho; num alvo sem Queimadura, que já acabou, não falha, mas causa
  metade), Névoa Curativa (Água: cura e
  Regen), Corrente Ascendente (Vento: Ímpeto), Pele de Pedra (Terra: Barrier).
- **Canalizar** (passiva, Arcano): chance de uma ação custar metade do MP.

**Alchemist, itens:**
- Os itens usados por ele rendem mais, e ele os arremessa à distância.
- Fora da batalha, prepara ingredientes, poções e itens especiais que só ele
  cria. Criar não gasta MP.
- A maioria das habilidades dele consome esses itens como material, e gasta
  MP. Usar um item pelo comando Item não gasta MP.
- Também tem algumas técnicas e magias comuns.

**Tamanho × tipo de arma:** todo
monstro e personagem tem um tamanho (Pequeno, Médio, Grande; personagens são
Médios), e o tipo da arma multiplica o dano conforme o tamanho do alvo. A
tabela é a do Ragnarok Online pré-renewal, copiada de propósito (já testada
em jogo); besta e zarabatana são nossas.

| Arma | Pequeno | Médio | Grande |
| --- | --- | --- | --- |
| Mãos nuas | 100% | 100% | 100% |
| Adaga | 100% | 75% | 50% |
| Espada de uma mão | 75% | 100% | 75% |
| Espada de duas mãos | 75% | 75% | 100% |
| Lança (uma ou duas mãos) | 75% | 75% | 100% |
| Machado (uma ou duas mãos) | 50% | 75% | 100% |
| Maça | 75% | 100% | 100% |
| Cajado e cetro | 100% | 100% | 100% |
| Soqueira | 100% | 100% | 75% |
| Katar | 75% | 100% | 75% |
| Arco | 100% | 100% | 75% |
| Besta | 75% | 100% | 100% |
| Zarabatana | 100% | 75% | 50% |

Sem livro, chicote, instrumento, arma de fogo nem shuriken (nenhuma classe
os usa).

**Identidade de cada tipo de arma:** além do tamanho, cada tipo tem um
Attack próprio e uma **assinatura** que vale para quem a empunha
(`WeaponKind::signature`). Cada peça tem o **seu** Atk e M.Atk escritos
(não há multiplicador por tipo): a tabela diz quanto o tipo costuma ter
sobre uma espada da mesma faixa e raridade. M.Atk: ~20% do Atk (a maça 50%;
o cajado o inverso, Atk ~40% do M.Atk). Ver **Faixas de equipamento**.

| Arma | Atk sobre a espada | Acerto base | Assinatura |
| --- | --- | --- | --- |
| Adaga | ×0,7 | 110% | +15% de crítico; +Agility (2 na loja da faixa 1, 3 nos comuns, mais nas raras); pode ir **nas duas mãos** |
| Espada | ×1,0 | 100% | +5% de crítico; deixa usar escudo |
| Espadão | ×1,35 | 90% | o maior Attack corpo a corpo; duas mãos |
| Lança | ×1,2 | 100% | +10% de crítico (estocada) |
| Machado | ×1,5 | 85% | +50% de dano no crítico |
| Maça | ×1,15 | 95% | ignora 30% da Defense (esmaga armadura) |
| Arco | ×1,05 | 105% | +5% de crítico |
| Besta | ×1,25 | 90% | ignora 15% da Defense (virote perfurante) |
| Zarabatana | ×0,6 | 105% | +15 pontos na chance dos status que o usuário causa |
| Cajado | M.Atk ×1,0 | 95% | Magic Defense; M.Atk alto, Atk baixo (~40% do M.Atk) |

**Duas adagas:** com uma adaga na mão direita, outra pode ir na esquerda
(no lugar do escudo). A segunda soma **metade do Atk e do M.Atk** dela; a Agility das
duas soma inteira, e a assinatura (+15% de crítico) conta uma vez. Trocar a
mão direita por outra arma (ou tirá-la) devolve a adaga da esquerda à bolsa.
O Warrior paga a metade; o **Assassino** (classe futura) terá uma passiva que
reduz essa perda.

Na prática (a calculadora da wiki mostra os números de cada nível): contra
um alvo médio e blindado, a maça e a besta lideram por ignorar armadura;
contra um grande, o machado (Warrior nível 15 contra o Crocodilo: 425 de
média, contra 369 do espadão), que em troca acerta menos e bate pouco em
pequenos; contra um pequeno, o arco. A adaga e a zarabatana batem pouco, e
compensam no crítico e nos status.

- **Cajados e cetros:** os neutros são corpo a corpo (Mage, Priest, Shaman; o
  Warrior também pode usar). Os elementais são de longo alcance, só para
  Mage, Priest e Shaman, e mudam o elemento do ataque comum sem gastar MP.
- **Warrior:** usa qualquer arma corpo a corpo menos a Katar. Só ele usa
  armas encantadas (com elemento), e o caminho Lâmina Elemental **só funciona
  com arma com elemento**. Não tem Guarda (é do Paladin, como Bloqueio com
  Escudo); tem Contra-ataque. A arma é escolhida antes da batalha, de
  acordo com a zona; não troca de arma no meio da luta.
- **Escudos:** Warrior e Paladin usam os mesmos escudos, mas o Paladin tem
  escudos melhores só dele.

**Armas:**
- As de duas mãos (arco, cajado, espadão, **soqueiras** do Monk) ocupam as duas
  mãos.
- O que vai na mão esquerda (escudo, arma secundária) depende da classe.
- Só o Assassin usa duas armas diferentes ao mesmo tempo.

**Inimigos (MVP):** ~8 tipos em 3 famílias (bestas, mortos-vivos, elementais),
cada um com uma fraqueza elemental e uma regra de IA marcante, mais 1 chefe com 2
fases.

### Campanha: capítulo 1

A história, a linha do tempo, as fichas e o enredo cena a cena estão em
`STORY.md`; aqui fica só a **estrutura** e as **regras de jogo**.

**Mundo:** três regiões em linha, de sul a norte, mais as Planícies a oeste de Valcrest e as Ravinas a oeste de Burrowood.

| Região | Instâncias | Inimigos |
| --- | --- | --- |
| **Brookhollow** (início) | O vilarejo: casa de Tauryen, praça, trigais, moinho, cemitério da colina; dois baús para quem explora antes de sair (no carvalho velho, o Pé de Lebre e 50 Kalds; na foz do rio, 3 Light Health Potions, 2 Light Mana Potions e 100 Kalds) | Nenhum: a primeira luta é na floresta |
| **Floresta de Burrowood** | A estrada (mais segura), a toca escondida, a nascente, a margem do riacho, o toco velho, o carvalho caído, o mirante, a mata fechada e o **acampamento goblin** de **Grosk Dente-Quebrado** (o chefe hobgoblin; abre quando Lyra entra); a **Ravina**, entrada das Ravinas de Burrowood (precisa da Corda, vendida na Loja de Ferramentas de Valcrest); secreto: o **Covil Escuro** (Lanterna; música *Dark Den*), uma instância própria e opcional, bem mais forte que a floresta: Morcegos da Caverna (15), Hobgoblins comuns (18) e Trolls da Caverna (23), que também vivem no Rio Subterrâneo, salão e covil com lutas fixas, poço de descanso no meio e tesouro no fim | Goblin, Goblin Arqueiro, Goblin Xamã (níveis 2–5), Lobo da Floresta, Saqueador; chefe **Hobgoblin** (nível 10, com 2 goblins) |
| **Valcrest** (cidade de fronteira) | A cidade (Guilda, quadro de missões, Arsenal, Boticário, Loja de Ferramentas, Pousada, Templo; Mercado e lojas de Magias e Técnicas fechados até serem reformulados, Taverna e Castelo fechados por ora; na chegada com Lyra, só o posto do exército até o relatório: ela avisa ao tentar outro caminho) e o **Esgoto de Valcrest**, 2 instâncias subterrâneas (guardas barram a entrada até a caçada aos ratos começar) | Nível 1 (Bronze, 6–9): ratos, gosma, barata; nível 2 (Prata iniciante, 14–18): rato mutante, sanguessuga, rastejador; chefe **Lich Ferido** (nível 53; HP e MP de um Elite do nível 53, 60000 e 2500, mas ferido: atributos −65% e começa com 4640 HP e 1375 MP; M.Atk 125; Raio Sombrio poder 26, Onda Sombria poder 13 em todos; quando os dois Esqueletos (os Zumbis erguidos) caem, usa **uma vez** o **Sopro Amaldiçoado**: Dano Verdadeiro de 80% do HP atual de cada herói, mais Slow, Silence e Exhaust por 30 s, cada um com a sua rolagem de resistência; depois dele, a próxima barra de ATB do Lich enche 75% mais devagar, a chance dos heróis se recuperarem), com dois Zumbis. O jogador vê o Lich preparando o Sopro (alvo: todos) e pode trocar os comandos dos seus heróis por poções, que chegam logo depois do golpe; os convidados se curam sozinhos. No simulador, a party do cenário vence ~35% quando só os convidados reagem e ~65% quando os heróis também reagem como um jogador. Esgoto 1: depósito, tanque de transbordo, sala das goteiras e o **cano antigo** secreto (Pé de Cabra). Esgoto 2: casa de bombas, galeria alagada, a **parede quebrada** (zona segura, sem monstros), descanso no meio do nível, a secreta **cisterna escura** (Lanterna) e a **grade enferrujada** (Pé de Cabra, só depois do Lich; antes, um lembrete do objetivo) que leva às **Galerias Gradeadas** (Morcegos do Esgoto, Gosmas Ácidas, Troll do Esgoto; altar de descanso no meio, tesouro no fim; música *Barred Galleries*). Um **Rio Subterrâneo** secreto (música *Hidden Current*) liga as Galerias ao Covil Escuro da floresta, nos dois sentidos; como o esgoto fecha depois do Lich, o rio é a entrada das Galerias, e só abre **depois do Lich e de uma quest futura** (investigar a passagem secreta do Covil, flag `den-passage-quest`), que ainda não existe. Encontros no esgoto: média de ~2 monstros, grupos de 4 raros; ratos deixam Poções |
| **Planícies de Valcrest** (oeste da cidade) | Entrada pelo **portão oeste** de Valcrest (os guardas barram até a missão das ervas: alguém importante está chegando). O **rio** ao sul, com 4 nodes seguindo para oeste (a margem das ervas entre eles); a **bifurcação** no centro, com saídas para oeste e noroeste (cidades futuras; fechadas: "Ainda tenho negócios em Valcrest"); ao norte/nordeste a entrada do **pântano** (fechada durante a missão: "O rio fica para o sul"; a instância vem depois) | 3 tipos de rio (crocodilo e outros; o crocodilo é o mais comum: ~metade dos grupos nas trilhas do rio, 70% na margem das ervas) e 4 de campo, níveis ~14–18; o **Elemental da Água** (nível 33) vem com a história: é um monstro à parte do Elemental comum (id `plains-water-elemental`, mesmo nome e retrato), com **metade do dano** (Magic 5 em vez de 42) e a oferta de fuga da Rain; é o chefe (categoria Boss). O Elemental comum (`water-elemental`, categoria Comum, nível 33), de spawn ainda não definido, bate inteiro e não oferece fuga |
| **Ravinas de Burrowood** (entrada no node Ravina da floresta, com Corda) | 18 nodes subindo: a trilha se divide em 2 ramos, um deles em mais 2, e o mais longo fecha um círculo; o **ninho** no alto (sempre aberto; a Harpia só aparece nele durante a caça); descanso no meio, baús | 6 tipos, níveis 19–28, mais fortes conforme se sobe; chefe **Harpia de Prata** (nível 28, 7595 HP, sozinha, imune a Terra): Splendid Barrier (Barrier + Magic Barrier 60 s, renova 3 turnos depois de acabar), Harpie Shriek (Silêncio em todos, 30 s), Flight (Voo 20 s aos 70% e aos 30% do HP; não renova enquanto ainda voa), Cross-cutter (2 alvos, só voando, a cada ~3 turnos), Thunderous Feather (Raio num alvo + Paralisia 15 s), Vendaval Cortante (Vento em todos + Slow 15 s, uma vez, com HP ≤ 20%), Lâmina de Vento (Vento num alvo); passivas **Contra-ataque 48%** (o do Guerreiro no nível 5: revida golpes físicos com o ataque básico) e **Sangramento** em 60% das magias de Vento que acertam (15 s) |

As **Catacumbas** (sob o castelo; Platina a Diamante) aparecem só como "???"
no salão do esgoto; a instância vem depois.

**Instâncias futuras (rank Ouro):** o **Pântano** (ao norte das Planícies), a
**gruta da floresta com o rio subterrâneo** e a **entrada secreta do esgoto**
de Valcrest. **Cenas e mecânicas pendentes** da continuação (depois das fichas
dos irmãos Ashby, em `STORY.md`): conselho de Delia e a regra de subir de rank,
a coleta de ervas (2–4 por coleta, cada uma com uma batalha sem emboscada;
chuva a partir de 6), o Elemental da Água (ataca só com magia, mas golpes
físicos o ferem normalmente, sem imunidade; Focus; fuga com timer de 15 s ao
perder 30% do HP; se a party fica, seja pelo botão Continuar ou pelo fim do
prazo, a próxima ação dele é a **Barreira Elemental**, uma vez por luta), o quarto na Guilda e o pesadelo, e a caça
da Harpia de Prata.

**Heróis e convidados:**

| Quem | Classe | Na party |
| --- | --- | --- |
| **Tauryen** | Guerreiro | Desde o início, nível 1 |
| **Lyra** | Arqueira | De Burrowood (entra no nível 3) até o relatório em Valcrest; volta no esgoto |
| **Cabo Merrick** | Paladino | Convidado no esgoto, nível 20, Mastery 12 |
| **Tobin** | Guerreiro | Convidado no esgoto, nível 10, Mastery 6 |

**Equipamento:** oito slots por herói: **mão direita** (arma), **mão
esquerda** (escudo; vazia sob arma de duas mãos), **cabeça, peito, pernas,
pés** (armadura), **capa** e **acessório**.
- **Armas:** adaga, espada, espada grande, lança, machado, maça, arco, besta,
  zarabatana e cajado. São de duas mãos: espada grande, lança, machado,
  arco, besta e cajado.
- **Armaduras:** três tipos, Metal (mais Defense), Leather (as duas, e
  esquiva) e Fabric (mais Magic Defense); cada classe veste um. Os comuns
  têm uma versão **rúnica** (menos Defense, mais Magic Defense): o que mais
  varia entre peças do mesmo tipo é a defesa física e a mágica.
- **Escudos:** Heavy (mais Defense), Sturdy (as duas) e Light (pouca, e
  esquiva).
- **Por classe:**

  | Classe | Armadura | Escudos | Armas |
  | --- | --- | --- | --- |
  | Warrior | Metal | Sturdy, Light | Adaga, espada, espada grande, lança, machado, maça |
  | Archer | Leather | Light (só com zarabatana) | Arco, besta, zarabatana |
  | Paladin | Metal | Heavy, Sturdy, Light | Espada, maça |
  | Mage | Fabric | — | Cajado |

- **Faixas de equipamento** (`content/world/equipment.json`): o nível para
  vestir é o da faixa, **1, 15, 40, 75 ou 99** (o 99 não é vendido). Feitas:
  as faixas 1 e 15. Em cada faixa, por tipo de arma e linha de armadura:
  - **Loja** (Common): a base, vendida no Arsenal (Cobre, Salgueiro, Junco,
    Carvalho, Linho, Couro cru, na 1; Aço, Composto, Laqueado, Cristal,
    Seda, Tachas, na 15).
  - **Dois comuns** (Common, só drop): ×1,3 da loja; o segundo troca um
    pouco de Atk por +4% de crítico (ou +12 de Precisão, nas armas que erram).
    Faixa 1: Bronze/Freixo/Bambu/Algodão/Couro e Ferro/Teixo/Osso/Lã/Couro
    endurecido; faixa 15: Aço-negro/Pau-ferro/Lua e Aço-estelar/Cerne/Estrela
    (com as versões rúnicas das armaduras).
  - **Semi-raro** (Rare, azul): ×1,6 e **um efeito**; cai a ~1–2%.
  - **Raro** (Epic, roxo): ×2,15 e um ou dois efeitos; ~0,3–0,5% (chefes:
    5–10%). O raro de uma faixa vale ao menos a loja da seguinte (espada:
    86 contra 85).
  - Espada de loja por faixa: 40, 85, 175, 258, (340). Armadura de metal da
    loja (cabeça, peito, pernas e pés juntos): 12 na faixa 1, 26 na 15
    (20/35/25/20%); couro 70% da Defesa e 55% de Magic Defense, tecido 35% e
    100%; escudos Heavy, Sturdy e Light ~45%, 32% e 20% de um conjunto.
- **Efeitos de equipamento** (`EquipmentDef.bonus`, `GearBonus`): atributos
  (+2 a +6), HP e MP máx. %, dano crítico %, pontos de Precisão, de Esquiva e
  de esquiva perfeita, e **passivas** do motor (`engine::Passive`):
  - mais dano contra uma **raça**, um **tamanho** ou **chefes**;
  - menos dano de uma raça, ou de golpes **à distância**;
  - **lançar uma magia** ao atacar (2–6%) ou ao ser atingido (8%: uma cura
    em si, uma magia no agressor), sem gastar MP;
  - **dreno** de HP ou MP pelo dano físico causado; **espinhos** (devolve
    parte do dano corpo a corpo); **economia** de MP; **triunfo** (derrubar
    um inimigo devolve parte do HP/MP);
  - as passivas da Mastery Tree também servem (chance de status, proteção
    de elemento, reforço de status, cura recebida, eco, contra-ataque…). O
    reforço de Queimadura faz a queimadura doer mais; o dos outros status dá
    mais dano em quem está com aquele status (Veneno, Congelado…);
  - **textos:** todo efeito se lê como "Nome +X%" ("Burn Damage +15%",
    "Damage on Beasts +20%"); o que dispara diz o quê e a chance ("Casts Rend
    When Hit (6%)");
  - **buff ao bater:** o lançar-ao-atacar com uma ação amiga cai em quem
    bate (Grito de Batalha, Pressa, Passo Leve, Mira Firme, 4–6%);
  - **revide de status:** o lançar-ao-ser-atingido com uma ação hostil cai
    em quem bateu (Sangramento, Lentidão, Cegueira, 6–8%). Duas ações só de
    status existem para isso: **Solavanco** (atordoa) e **Dilacerar**
    (sangramento); disparadas pelo equipamento, não gastam MP;
  - **peça com custo:** um atributo negativo (−3 de Agility), **Fragilidade**
    (recebe +10% de dano de qualquer um) ou **Infortúnio** (chance de cair
    num status depois de cada ação: a Máscara de Ninar faz dormir);
  - **Volta Inteiro:** revivido, volta com HP e MP cheios (Amuleto do
    Alvorecer);
  - **saque por raça** (`bounties`): cada inimigo da raça derrotado tem a
    chance de deixar um item a mais (a Lança de Javali tira Poções Leves de
    Feras; o Malho-Lanterna, Pedras da Revivência de mortos-vivos). Conta o
    equipamento de toda a party.
  - Toda peça Rare ou Epic tem pelo menos um efeito além de números.
- **Sets** (`content/world/sets.json`), a partir da faixa 15: peças **Epic**,
  cada uma com um bônus próprio (+5 no atributo do set e um número do tema:
  HP +3%, Precisão +4 ou MP +4%) e que, **todas vestidas**, dão ainda o
  bônus do set. Faixa 15: **Guarda-Carneiro** (metal: Vitality +8, HP +10%,
  −10% de dano de Feras), **Corredor-do-Vento** (couro: Agility +6,
  Precisão +10, −15% de dano à distância), **Sábio-das-Marés** (tecido: Magic
  +6, MP +15%, −10% de MP). As peças caem de monstros diferentes das
  Planícies e das Ravinas (~2%). A wiki e o menu mostram o set de cada peça.
- **Capa e acessório:** no mínimo Rare; nunca à venda: caem de monstros (a
  Capa da Tempestade, que Rain já traz, também: 0,3% do Espírito do Vendaval).
  Um equipamento pode aumentar o dano de um elemento (a Capa da Tempestade de
  Rain: +20% em Raio; o Amuleto da Água: +20% em Água).
- **Janela da loja:** uma tela como as do menu. No topo, Comprar ou Vender
  (Tab), o dinheiro e Sair. Embaixo, três colunas: os tipos (←/→), agrupados
  em Armas (Espadas, Lanças, Machados…), Armaduras, Escudos e Outros
  (Acessórios, Ferramentas, Loot), mais Itens, só os que têm algo; o que há
  no tipo, com o preço; e o que está sob o cursor: preço, quantos o
  jogador tem e o que é (o efeito de um item; os números de uma peça, o dano
  por tamanho de uma arma e quem da party pode usar). Enter compra ou vende um.
- **Lojas:** vendem só a peça de loja de cada faixa, a preços **absurdos**:
  o resto vem de drops e baús. Qualquer loja compra qualquer item ou equipamento por **20% do
  preço listado**, e itens etc pelo preço deles.
- **Drops:** **todo equipamento cai de pelo menos um monstro**, inclusive
  as peças de loja e o equipamento inicial dos heróis (o `content-check`
  exige); só itens de missão ficam de fora. Os comuns da faixa caem a ~3%
  dos monstros dela (faixa 1 até o esgoto e o Subterrâneo; faixa 15 nas
  Planícies e Ravinas); os
  semi-raros e raros com efeito ligado ao monstro (a Espada do Guarda-Sebes,
  boa contra goblinoides, cai de goblins); chefes deixam peças boas com
  frequência.

**Mural da Guilda:** mostra **5 missões sorteadas** da lista do **rank do
jogador** (~20 por rank: Bronze com os monstros até as Planícies, Prata com
os das Planícies, Galerias e Ravinas). Toda missão do mural pede a **prova da
caça** de um monstro (Rabo de Rato, Insígnia Goblin, Unha de Troll…): cada
monstro deixa **uma, sempre (100%)**, mas só enquanto a missão dele estiver
ativa e faltando provas. Só **uma missão do mural fica ativa por vez**; o
jogador troca quando quiser, e as provas ficam na bolsa (aba Itens-chave):
o progresso é o que ele carrega. A missão se **entrega no mural**, com todas
as provas: elas saem da bolsa, a recompensa vem e outra missão é sorteada
para o lugar dela. A **recompensa é sorteada quando a missão entra no
mural**, pela tabela do rank (`content/world/rewards.json`): Bronze
2000–3000 Kalds; Prata 4000–6000 Kalds e uma peça da lista de Prata (20
comuns e 5 raras da faixa 15). A mesma missão paga diferente cada vez que
aparece. Ao subir de rank, o mural é sorteado de novo.

**Missões da história** (ratos do esgoto, ervas, crocodilos, Harpia de
Prata) ficam fora do mural: a história as dá, contam sozinhas e pagam pela
mesma tabela do rank ao completar. Os ratos e os crocodilos também pedem a
prova (100%): 16 rabos de rato (a esquadra aparece aos 6) e 13 escamas. A
caçada da Harpia de Prata conta a morte e paga também uma **Caixinha
Surpresa** (`content/world/boxes.json`): aberta no menu de itens, dá uma peça
**Épica** sorteada da faixa 15. Vencida a Harpia, o objetivo manda entregar
as penas a Delia, e a cena da entrega dá o **rank Prata** à party (`set_rank`).
O texto diz **"Obtenha"** (ex.: "Obtenha 16
rabos de rato"), nunca "Mate".

**Missões de coleta:** um node de coleta (ex.: a margem das ervas) só
funciona com a missão ativa; cada coleta sorteia uma quantidade (ex.: 2–4) e
traz uma batalha (sem emboscada); o que foi colhido só conta se a batalha for
vencida. Uma missão pode começar já com progresso (os irmãos entram na party
com 2 escamas: a caçada começa em 2/13).

**Lutas de node com condição:** um node de batalha pode ter `when`; fora
dela o lugar fica aberto, sem a luta (a Harpia de Prata no ninho só durante a
caça).

**Céu:** a história muda o céu do mapa (limpo, chuva, noite e chuva); o mapa
mostra a chuva e o escuro, e a tela de batalha também (a chuva e o escuro da noite). À noite, as saídas da cidade fecham por flag: os
portões sul e oeste devolvem o jogador para dentro (um node pode ter vários
eventos de chegada; vale o primeiro cuja condição vale), e o esgoto segue
fechado.

**Convidados são só leitura:** cada convidado luta com a **Mastery que
traz** (a build dele em `heroes.json`) e, se a cena que o traz nomear
habilidades, com elas também, no **nível 1**. Ele não ganha EXP nem Mastery
EXP, não sobe nenhuma habilidade e o jogador não troca o equipamento dele;
se voltar noutra cena, pode trazer outras. O menu mostra tudo dele, sem
editar.
- **Gambits próprios:** um herói pode ter gambits só dele (`gambits` em
  `heroes.json`), no lugar dos da classe; é como um convidado luta do jeito
  dele.
- **Merrick** (Paladino, Mastery 12): o guarda veterano que protege.
  Maestria de Escudo 2, Cobrir 2, Aura de Proteção, Armadura Pesada 2, Golpe
  de Escudo, Fortaleza, Graça, Remendo, Purificação, Determinação e Vigor
  Abençoado. Gambits: Revival Stone num caído, Graça em si abaixo de 35%,
  Strong Health Potion abaixo de 25%, Remendo e Health Potion abaixo de 40%,
  Purificação em Veneno, Silêncio ou Paralisia, Cobrir sempre que não
  estiver, Fortaleza abaixo de 60% e Golpe de Escudo no mais forte.
- **Tobin** (Guerreiro, Mastery 6): o soldado novato de lança. Maestria de
  Hastes 2, Golpe Pesado 2, Derrubar e Vigor de Batalha 2. Gambits: Health
  Potion abaixo de 35%, Antídoto em Veneno, Derrubar em quem voa (os
  morcegos do esgoto) e Golpe Pesado no mais forte ou contra 3 ou mais.

**Convidados usam a própria bolsa**, nunca a mochila do jogador: cada um
entra em toda batalha com os itens dele, renovados a cada luta (Merrick: 3
Health Potions, 1 Strong Health Potion, 1 Revival Stone; Tobin: 3 Health
Potions, 1 Antidote).

**Regras do capítulo (implementação)** — valores iniciais, calibrados no
simulador:

- **Mundo em dados:** `content/world/` descreve regiões, instâncias, nodes,
  trilhas, monstros, heróis, diálogos, lojas e missões; nada de história no
  código.
- **Nodes:** caminho, saída, batalha fixa (uma vez), chefe, baú (uma vez), NPC,
  loja, templo, **pousada** (cura pagando e deixa Bem Descansado) e **lugar
  fechado**; um NPC pode ter o **mural de missões** (o da Guilda fica no
  próprio node da Guilda: botão "Ver missões", tecla B; o mural lista as
  missões à esquerda, com o rank ou "Em andamento", e mostra à direita a que
  está sob o cursor: quem dropa a prova, com retrato e nível; onde esses
  monstros aparecem; as provas na bolsa e a recompensa (Kalds e a peça);
  Enter aceita, ou entrega a ativa quando ela tem todas as provas) (uma porta trancada, uma loja que ainda não abre; o nome pode ser
  "???"). Um node pode disparar uma cena ao chegar. Trilhas e nodes podem
  exigir ou proibir **flags** da história.
- **Lugar de descanso é seguro:** uma trilha que chega a um templo, altar
  ou pousada não tem encontros (nem dá para emboscar ali); o
  `content-check` recusa. Os monstros ficam nas trilhas vizinhas: nas Ravinas,
  os do Quebra-Vento passaram para as trilhas além do Zigue-Zague; nas
  Galerias Gradeadas, o Altar e o que só se alcança por ele (desmoronamento,
  poço do troll, foz do rio) ficaram sem encontros, e as trilhas da galeria
  dos morcegos subiram de 40% para 50%.
- **Encontros ao andar:** cada trilha tem chance de 0–100% e uma lista de
  **grupos fixos** (combinações escolhidas à mão, com peso), montados pelo
  nível médio da área: monstros fortes vêm em número limitado (ex.: no máximo
  1 Goblin Xamã, 1 Saqueador ou 1 Rastejador por batalha). Só entram grupos de
  **até 3 inimigos**, ou até o tamanho da party quando ela é maior (party de
  4: grupos de 4). Um grupo pode ter condição (`when`): em Burrowood, os
  grupos de 3 só aparecem depois de encontrar a Lyra. 5% dos encontros são emboscada inimiga; em batalhas fixas o
  jogador pode tentar **Emboscada** (efeito em 20%).
- **Furtar** (Saqueador): a chance é a da habilidade (40%) de levar 1 item
  aleatório da mochila; o item furtado aparece sobre quem foi roubado ("Furtado: Poção").
  Com o item na mão, a próxima ação dele é **Fugir** (anunciada enquanto a
  barra enche, como qualquer ação): ao sair, vai embora com o item. Derrubá-lo
  antes devolve o item ("Recuperado: Poção" sobre ele). Quem foge não dá EXP, Kalds, itens nem conta para
  missões.
- **Party:** até **4** heróis. A história pode pôr e tirar heróis; quem sai
  guarda nível e equipamento para quando voltar. **Convidados** agem pelos
  próprios Gambits (o jogador só comanda os fixos) e não ganham experiência.
- **Diálogos e efeitos da história:** flag, herói entra ou sai, itens,
  dinheiro, cura, rank da Guilda, missão, objetivo de campanha na tela,
  viagem (corte para outro lugar), cena na fila (toca depois de uma batalha),
  auto save e batalha (de chefe ou não).
- **Missões:** as do mural (ver Mural da Guilda) e as da história, que
  contam provas, mortes ou coletas. O contador de uma missão da história
  pode disparar uma cena no meio do caminho. Na tela: o **objetivo de
  campanha** no topo e as missões abaixo (as da história e a ativa do
  mural), com o progresso.
- **Lojas:** toda loja vende pelo **preço de tabela** do item, da peça ou da
  ferramenta: o mesmo em qualquer lugar. Qualquer loja compra de volta por
  1/5 da tabela (ferramentas não se vendem).
- **Ranks da Guilda:** Bronze (níveis 1–15), Prata (16–30), Ouro (31–45),
  Platina (46–60), Diamante (61–80), Oricalco (81–99), Draconita (100+). Valem
  para aventureiros, missões, monstros e áreas. Humanos vão até o nível 99;
  criaturas, até o 130.
- **Experiência:** só heróis em pé (e não convidados) ganham; os nocauteados
  voltam com 1 HP. XP para o próximo nível = **`12 × nível³`** (íngreme: o
  começo é rápido, o resto pede os lugares difíceis do mundo). HP e MP
  **continuam entre batalhas**.
- **Moeda:** **Kald** (plural Kalds), a mesma em todos os reinos; número na
  HUD.
- **Equipamento:** ver Equipamento acima (oito slots).
- **Derrota:**
  - **Campaign:** tela de **Game Over** e volta ao último **auto save** (o
    que veio depois se perde; a sorte dos encontros segue, sem repetir a
    mesma emboscada).
  - **Multiplayer:** a party ressuscita no último Templo onde salvou
    (penalidade a decidir).
- **Auto save (só Campaign):** ao mudar de instância, em momentos da história
  (efeito da cena), ao descansar (templo, pousada, nascente, salas de
  manutenção) e **antes de todo chefe**: antes de um chefe num node, o
  jogador volta ao mapa livre para se preparar; antes de uma emboscada ao
  chegar num lugar, volta ao node anterior.
- **Save:** cada passo no mapa, fim de batalha, compra e diálogo concluído
  grava no servidor (o auto save é outra coisa: o ponto de volta do Game
  Over). **Progresso compartilhado da conta:** flags e nodes explorados (só a
  Campaign libera; o Multiplayer vê o resto como barreira). **Save por modo:**
  posição, party, inventário, Kalds, rank, missões e Templo. Um save de outra
  **versão do conteúdo** (`epoch` em `start.json`) recomeça do zero. A
  gravação corre em segundo plano: a batalha nunca espera o banco (vale
  só o estado mais novo), e a conexão só fecha depois de gravar o último.
- **Batalha interrompida:** a batalha fica no save com o registro do que
  aconteceu; ao voltar ela **continua exatamente de onde parou** (o motor é
  determinístico e refaz o registro). Recarregar não foge, não pula chefe e
  não desfaz uma luta ruim.
- **Tempo de batalha na Campaign:** Active ou Wait (preferência do navegador;
  Wait por padrão), no seletor do topo ou com **T** durante a batalha.
- **Multiplayer:** bloqueado na escolha de modo até a história liberar.

**Calibragem** (`make sim-campaign RUNS=8`, a IA jogando pela party e
treinando antes dos chefes como um jogador faria): chega a Valcrest no nível
5, desce ao nível 2 do esgoto no 8, enfrenta o Lich no 10 e termina o
capítulo no **12** (10 a 13); 1 a 7 derrotas, 29 a 42 minutos de batalha.
Cada luta do capítulo tem um cenário no sandbox (`sandbox/ch1-*.json`), com o
nível escolhido pela URL.

**Como a tela funciona:** depois do login, `/play` mostra a escolha de modo.
No mapa, as setas andam até o vizinho naquela direção (ou clique no node),
Enter/Z usa o node, Esc abre a party e M o mapa-múndi. Como uma trilha em
diagonal ao lado de uma reta não tem seta própria, **Mover** (botão na caixa
abaixo do mapa, ou **Tab**) lista todos os lugares a um passo, em sentido
horário a partir do norte, cada um com a seta da direção e o nome: ←→ trocam
o destino (↑↓ trocam de linha quando passam de 4), o destino sob o cursor e
a trilha até ele acendem no mapa, Enter vai, Esc/X ou Tab fecham.

### Wiki

- **Wiki do jogador** (`/wiki`, com login): vai sendo liberada conforme o
  jogador avança.
  - **Monstros:** a página inteira (atributos, fraquezas, ações, drops, onde
    aparece) depois da **primeira luta** com ele, mesmo perdida e com Game
    Over.
  - **Itens e equipamentos:** ao ter um (achar, ganhar, comprar, vestir) ou
    ao vê-lo numa loja. A página mostra os dois preços: **compra** (o que as
    lojas pedem, o mesmo em todas, ou "só drop" quando nenhuma vende) e **venda** (o que qualquer loja paga: 1/5 do
    preço de tabela). A lista de equipamentos se divide em **abas por slot**
    (Todos, Armas, Escudos, Cabeça, Peito, Pernas, Pés, Capa, Acessório; o
    endereço guarda a aba), cada uma com os números que importam ali (arma:
    Ataque, Ataque Mágico, acerto; o resto: Defesa e Defesa Mágica).
  - Toda página longa tem um botão **Voltar ao topo** no canto.
  - Na página de uma peça, quem pode usar vem primeiro ("Qualquer" quando
    toda classe pode); os números de um **acessório** aparecem como
    **efeitos** (Agilidade +2), junto das passivas.
  - Dois monstros de mesmo nome se distinguem **só na wiki** por uma nota
    pequena ao lado do nome (`wikiTag` no conteúdo: o Elemental da Água da
    emboscada é "campanha"); na batalha o nome é o mesmo.
  - **Ações:** as que algum herói da party conheceu, mais as dos monstros e
    itens já liberados.
  - **Batalha** (status e elementos): tudo liberado desde o começo.
  - **Lugares:** cada instância com os nodes que o jogador já pisou. No
    topo, um **minimapa** do lugar com o terreno, as trilhas e os nodes
    numerados como no índice; os vizinhos ainda não pisados aparecem como
    "?". Em cada node: a descrição; para onde a saída leva; quem conversa (e
    as missões postadas); o conteúdo do baú; os monstros que podem aparecer,
    com o nível (das trilhas que tocam o node, da luta fixa ou da coleta; os
    ainda não enfrentados só contados). Abaixo, as **cenas da história** e as
    **conversas da party** escritas fala por fala (`Personagem: "fala"`), só
    as já vistas, com as não vistas contadas entre parênteses; por último,
    todos os pensamentos do **Olhar ao redor**, mesmo os não vistos. A conta
    guarda as cenas vistas; um save de antes disso conta como vistas as cenas
    que definiram flags que ele tem e as conversas que já teve. Na wiki
    completa, tudo.
  - O que o jogador conhece fica no progresso compartilhado da conta; o Game
    Over não o tira.
- **Wiki completa** (`/sandbox/wiki`, só nas builds com sandbox): tudo o que
  o conteúdo tem, para o autor.
- **Calculadora de dano** (seção das regras, nas duas wikis): escolhe classe,
  nível, atributos (o crescimento da classe ou distribuídos à mão, com o
  orçamento de pontos do nível: o que a distribuição da classe custaria
  naquele nível), equipamento por slot, a **build da Mastery** (cada
  habilidade no nível e com a opção de cada nível, por caminho; as passivas
  contam; mostra os pontos gastos de 90), a habilidade usada (uma da build,
  ou o ataque comum) e o monstro (ou um alvo neutro: sem Defesa, sem
  elemento, médio). O servidor responde com os números da própria batalha
  (a mesma conta do golpe, sem os sorteios), e a página mostra:
  - Attack, Magic Attack, HP, Defesa e Defesa Mágica da build;
  - o **passo a passo** do golpe: Attack, poder, defesa do alvo, depois da
    defesa, bônus, atributo secundário, arma × tamanho, bônus na fraqueza,
    elemento, barreira, reduções, o dano por golpe (a faixa da rolagem),
    golpes, chance de acertar, crítico (ou eco: chance, dano e faixa) e
    quantos usos derrubam o monstro (só os passos que mudam algo);
  - **o que o monstro faz com você:** cada ataque dele contra o herói, com
    dano, acerto, crítico e quantos derrubam o herói;
  - **contra todos os monstros:** a mesma habilidade em cada monstro
    (na wiki do jogador, só os que a conta conhece), ordenável.
  O monstro está inteiro (sem buffs, sem status).
- **Página do equipamento:** a arma mostra Attack e Magic Attack lado a
  lado, e o Base hit % ao lado do **dano por tamanho** (pequeno, médio,
  grande).
- **Formato:** um site de banco de dados profissional, claro, à parte do
  visual do jogo (no estilo do RateMyServer para Ragnarok).
  - **Cabeçalho** com busca em tudo (monstros, itens, equipamentos,
    habilidades) e idioma; **barra lateral** com as seções e quantas entradas
    cada uma tem.
  - **Listas** em tabelas densas, ordenáveis por coluna, com filtro por texto
    (e por elemento, nos monstros).
  - **Página de cada entrada:**
    - monstro: bloco de dados (retrato, nível, HP, MP, rank, elemento, XP,
      kalds, atributos, imunidades), dano recebido por elemento, loot (item na
      cor da raridade, quantidade, chance, frequência), habilidades,
      comportamento e onde aparece;
    - item e equipamento: dados e quem os dropa;
    - habilidade: o que faz, os números e quem a usa.
  - **Regras:** a tabela elemental (tiers, relações, regras e a tabela
    completa ataque × alvo, calculada pelo servidor) e os status.
  - Chefe, na wiki, é o monstro mais forte de uma luta de chefe.

### Loop do jogo

> **A rediscutir:** o loop abaixo era o da "torre", antes do mapa-múndi. Fica como
> referência até fecharmos as mecânicas.

1. Escolhe a party (3 heróis no single-player).
2. Sobe um andar: 1 a 3 batalhas por andar.
3. Ganha XP, gil e drops.
4. A cada 3 andares, sala de descanso: cura total, loja, troca de equipamento.
5. Andar 10: chefe. Vencer libera o próximo ciclo com inimigos mais fortes.

**Progressão: duas barras de experiência** (como base e class exp do Ragnarok
Online):

| Barra | Nível | Cada nível dá |
| --- | --- | --- |
| Base | 1 a 99 | Atributos (heróis: automático; Personagens Online: pontos para distribuir) |
| Mastery | 0 a 75 | 1 ponto de Mastery Tree; a cada 5 níveis de Mastery, +1 ponto de bônus |

- Total máximo: 75 + 15 bônus (níveis de Mastery 5, 10, 15, …, 75) = **90
  pontos** de Mastery Tree.
- No nível base 99 o personagem para de ganhar experiência de base e passa a
  ganhar só de Mastery, até o Mastery 75.
- Monstros e missões dão experiência de base e de Mastery.
- Meta de balanceamento: ao chegar no nível base 99, o personagem está por volta
  do Mastery 60–63; os últimos pontos vêm depois.
- Equipamento por classe, em 8 slots (ver Equipamento, no capítulo 1). Sem
  crafting no MVP.

### Áreas de caça

Monstros e áreas são desenhados em torno de **três focos**, com troca entre eles
(como as hunts do Tibia): onde se ganha muita experiência costuma dar prejuízo,
e onde se ganha muito loot costuma dar pouca experiência.

| Perfil | Experiência | Loot / dinheiro | Para quê |
| --- | --- | --- | --- |
| Foco em base | Alta (base) | Baixo; gasto com consumíveis maior que o ganho | Subir de nível |
| Foco em Mastery | Alta (Mastery) | Baixo | Pontos de Mastery Tree |
| Foco em loot | Baixa | Alto | Fazer dinheiro |
| Balanceada | Média | Médio | Jogo do dia a dia |
| Perigosa | Ruim | Ruim | Exige atenção; chance pequena de um **item raro** |

- O perfil é definido no conteúdo de cada área de instância e de cada monstro.
- **O jogo não mostra o perfil:** o jogador descobre explorando.
- **Suprimentos são o principal freio da inflação:** o "prejuízo" das áreas de
  experiência vem de consumíveis (poções). Runas podem vir depois, também como
  fonte de renda entre jogadores.
- **Itens raros por drop** (como as cartas do Ragnarok Online, que se encaixam
  em equipamentos): opção para o futuro, se o balanceamento pedir.
- **Munição básica infinita.** Munição especial (fogo, veneno, perfurante) é um
  consumível **opcional**: gasto que o jogador escolhe para ganhar eficiência,
  nunca um imposto obrigatório de uma classe só.

### Categorias de monstro

Todo monstro tem uma categoria (`rank` no conteúdo, `engine::MonsterRank`;
comum por padrão). Na batalha, o aro do retrato mostra a categoria (Elite:
duplo prateado com 4 pedras; Miniboss: roxo com 8 pontas; Chefe: dourado com
12 pontas e gemas; Invocado: tracejado) e a wiki diz a categoria. Decisão em `docs/decisions/0068-monster-categories-and-rare-spawns.md`.

| Categoria | Onde | Chance | Volta |
| --- | --- | --- | --- |
| **Comum** | Grupos das trilhas e pontos de coleta | Pela trilha | Sempre |
| **Elite** | Um por mapa com encontros (`elite`; no Esgoto, só no nível 2) | 5% de qualquer encontro sorteado do mapa: um monstro do grupo vira o Elite (o grupo não cresce; nunca 2) | Sempre |
| **Miniboss** | 2–3 nodes do mapa, nunca descanso (`rares`) | 1% ao chegar a um deles, no lugar de um comum do grupo da trilha | 2–3 h reais depois de cair, para **todos** |
| **Chefe** | Lutas de história; os de respawn num node fixo (nenhum ainda) | História: a luta; respawn: 100% | 6–8 h (os de respawn) |
| **Invocado** | Quem entra na batalha por Invocar ou Reanimar | — | Não dá EXP nem loot; cai junto com quem o chamou |

- **Lutas de história** nunca ganham Elite nem raro.
- **Modo História:** o mapa pode segurar o Elite por uma condição (`when`);
  a floresta e o Covil só o mostram depois do relatório da Lyra em Valcrest
  (`report-done`). O modo Online ignora a condição.
- **O respawn é do servidor** (tabela `rare_spawns`, sobrevive a reinícios).
  O jogo só sabe se o raro está vivo; a primeira vitória sorteia a volta e o
  marca caído na hora, e vitórias seguintes não mudam o horário (segurar a
  luta não atrasa o respawn). O cliente nunca vê o horário; a wiki mostra só
  os nodes, a chance e a faixa de horas.
- **Miniboss e chefe são firmes** (Firmeza, metade do Dreno de Mana, os
  bônus "contra chefes" dos equipamentos). Elite não.
- **Chefes nunca ficam Atordoados, Silenciados nem Exaustos**
  (`MonsterRank::status_immunities`, nem com Doença): qualquer um deles
  decidiria a luta ali.
- **Números** (ajustados no simulador, cenários `sandbox/elite-*` e
  `sandbox/miniboss-*`, contra uma party do nível do mapa): o Elite vence a
  party ~5–15% das vezes (HP ~3–7× e Atk ~1,5–3× do comum mais forte do
  mapa, EXP ×4 e Kalds ×4 do comum de mais EXP, uma peça Rare da faixa
  5–8%); o Miniboss ~25–30% (EXP ×10, Kalds ×8, uma peça Epic 15–25%).

| Mapa | Elite (nível) | Miniboss (nível, nodes) |
| --- | --- | --- |
| Burrowood | Lobo Dorso-de-Espinho (7) | — |
| Covil Escuro | Matriarca Asa-Sombria (25) | — |
| Rio Subterrâneo | Troll Dorso-de-Musgo (17) | — |
| Esgoto 2 | Mãe-Sarna (19) | Serpe do Lodo (22; Poço das Sanguessugas, Canal de Lama, Corredor dos Rastejadores) |
| Galerias Gradeadas | Lodo de Bile (20) | — |
| Planícies | Touro Chifre-de-Ferro (20) | — |
| Ravinas | Harpia Crista-de-Tempestade (29) | Velho Bico-de-Granito (32; Trilha do Vento, Beira do Penhasco, Crista Leste) |

### Experiência em party

A métrica de balanceamento é **experiência por hora**, não por batalha: com a
ATB, 3 personagens terminam uma batalha ~3× mais rápido que 1.

- **Divisão igual por personagem:** a experiência da batalha é dividida entre
  todos os personagens da party, sejam do mesmo jogador ou de jogadores
  diferentes. Por hora, solo e party empatam; a party ganha em segurança e
  suprimentos.
- **Bônus por jogador distinto na party** (ex.: +20% com 2, +40% com 3),
  calibrado com o simulador medindo experiência por hora de cada formação. Só
  conta jogadores que **agiram** na batalha (contra contas secundárias paradas).
- **Faixa de nível para dividir:** no estilo do Ragnarok Online clássico, os
  níveis base do maior e do menor da party precisam estar a até 10 níveis.
- **Penalidade por diferença de nível:** experiência (e drop) caem
  gradualmente quando o personagem está muito acima do nível do monstro. Tabela
  própria, calibrada no simulador. Inspirada no Renewal do Ragnarok Online, a
  curva também **premia** caçar um pouco acima do próprio nível.

### Raridade de itens

| Raridade | Cor |
| --- | --- |
| Common | Cinza |
| Rare | Azul |
| Epic | Roxo |
| Legendary | Laranja |
| Unique | Vermelho |

A raridade é do **item** (a cor dele). A chance de cada drop é outra coisa: é
do monstro, e a wiki a classifica por frequência (Comum ≥30%, Incomum ≥15%,
Semi-raro ≥5%, Raro ≥2%, Muito raro abaixo).

**Drops:**
- **Rolagem:** cada item listado de um monstro rola **sozinho**, então todos podem cair de uma vez.
- **Chance:** vai de 0,01% a 100%, escrita como texto no conteúdo (`"0.05%"`).
- **Quantidade:** um drop pode vir em quantidade, sorteada por igual entre mínimo e máximo (`"count": [1, 3]`).
- **Unique:**
  - cai com 0,01%, sozinho;
  - **uma vez por conta em cada modo**, e a conta só tem 1 em cada modo;
  - não cai se a conta já tem o item naquele modo, mesmo que ele tenha vindo de troca no Multiplayer.

### Loot em party (Modo Online)

- **Gerado uma vez por batalha**, nunca por jogador (um item raro não se
  multiplica pelo tamanho da party).
- **Direitos por jogador, não por personagem:** quem leva 2 personagens não tem 2
  chances. Experiência é por personagem; loot, por jogador.
- **Faixas:**
  - **Dinheiro:** dividido igualmente entre os jogadores.
  - **Itens abaixo da raridade de leilão:** rodízio/sorteio automático.
  - **Itens a partir da raridade de leilão** (padrão: Rare; configurável pelo
    líder): **leilão** estilo Blade & Soul. Cada jogador dá um lance ou passa;
    o maior lance leva, e o valor é dividido entre os outros membros. Se todos
    passarem, o item é sorteado entre todos.
- O leilão roda num painel lateral com prazo (20–30 s) e **não trava o jogo**.
- **Lance só com dinheiro Tradeable.** O leilão só redistribui dinheiro; não cria
  nem destrói.
- **Modos da party:** leilão (padrão), só sorteio, ou o líder distribui.
- **Configuração:** quem cria a party define modo e raridade de leilão sem
  votação. Quem vai entrar **vê essas configurações antes de aceitar**.
- **Mudança depois:** o líder propõe, só **fora de batalha**; todos são avisados
  e votam. Propor conta como voto a favor do líder; quem não responde no prazo
  conta como **contra**. Maioria aprova; **empate rejeita** (numa party de 2, o
  outro jogador tem, na prática, poder de veto).

**Arte:** toda feita em SVG no estilo da seção 2. **Som:** música e efeitos de
pacotes com licença livre — anotar a licença de cada um em
`apps/web/public/assets/CREDITS.md`.

---

## 5. Arquitetura técnica

Servidor em **Rust**, banco **Postgres**, cliente **SPA em Vite + React +
TypeScript**, tudo em Docker. A engine de regras é um crate Rust puro que roda no
servidor (a verdade) e pode rodar no navegador via **WebAssembly** (só para
prever e suavizar a tela).

| Camada | Escolha | Por quê |
| --- | --- | --- |
| Engine de regras | Rust puro (`crates/engine`), sem I/O | Enums + `match` exaustivo modelam status, comandos e eventos; compila para o servidor e para WASM |
| Servidor | Rust: `tokio` + `axum` | Concorrência sem GC; um ator (task) por sala |
| Banco | Postgres 17 + **SQLx** | Queries verificadas contra o schema em tempo de compilação; migrations versionadas |
| Protocolo | WebSocket com JSON, tipos definidos em Rust e **gerados** para TS (`ts-rs`) | Uma única definição; o TypeScript acusa quando o servidor muda |
| Cliente | Vite + React + TypeScript (SPA, sem SSR) | O jogo vive atrás de login, numa conexão WebSocket; SSR não traria nada |
| Mapas | SVG dentro do React | Nodes e trilhas são elementos clicáveis; sem engine de jogo |
| Efeitos de batalha | CSS (cortes, brilho de magia, números flutuantes); PixiJS só se os efeitos pedirem mais | Leve e sem dependência enquanto CSS bastar |
| Conteúdo | Arquivos JSON validados por JSON Schema gerado do Rust (`schemars`) | Editável sem recompilar regras; autocomplete e validação no editor |
| Traduções | Project Fluent (`.ftl`), `en-US` padrão e `pt-BR` | Plural e gênero tratados; mesma biblioteca existe em Rust e JS |

### Estrutura de pastas

```
rpg/
├── Cargo.toml              workspace Rust + [workspace.lints]
├── crates/
│   ├── engine/             regras puras: ATB, combate, status, IA, viagem, encontros
│   ├── content/            tipos do conteúdo, carga e validação (+ binário content-check)
│   ├── protocol/           mensagens cliente↔servidor (gera os tipos TS)
│   ├── server/             axum, salas, contas, persistência (SQLx)
│   └── sim/                CLI: roda batalhas por seed, simula balanceamento
├── content/                dados do jogo (JSON): classes, monstros, itens, mapas…
├── locales/
│   ├── en-US/*.ftl         textos do jogo (padrão)
│   └── pt-BR/*.ftl         tradução
├── migrations/             SQL versionado (SQLx)
├── web/                    Vite + React + TS
│   └── src/protocol/generated/   tipos gerados — nunca editados à mão
├── docs/decisions/         um arquivo curto por decisão (ADR)
├── Dockerfile              multi-stage: build Rust + build web → imagem distroless
├── docker-compose.yml      produção: rpg_app + rpg_db
├── docker-compose.dev.yml  desenvolvimento local
├── Makefile                up / up-d / down / logs / build / check / dev-*
├── CLAUDE.md               mapa do projeto e regras (criado na fase 0)
└── PLAN.md                 este arquivo
```

Direção das dependências — imposta pelo Cargo, um import fora dela não compila:

```
protocol ──▶ engine ◀── content
    ▲          ▲           ▲
    └──────  server  ──────┘          sim ──▶ engine, content
```

`engine` não conhece banco, rede nem relógio.

### Engine

- **Determinística:** mesma seed + mesmos comandos = mesma batalha. PRNG com seed
  e versão fixada, só aritmética inteira (porcentagens em pontos-base), nenhum
  acesso a relógio ou aleatoriedade do sistema.
- **Passo fixo:** `step()` avança exatamente 1 tick (100 ms). O servidor chama a
  10 Hz.
- **Saída em eventos:** cada passo devolve eventos tipados (`DamageDealt`,
  `StatusApplied`, `Knockout`, `BattleWon`…). O cliente só anima eventos, nunca
  calcula regra.
- **Erros de regra são valores:** um comando inválido devolve um erro tipado
  (`CommandError::AtbNotFull` etc.), nunca pânico.

### Servidor

- **Um ator por sala:** cada sessão do Modo História e cada party online é uma
  task `tokio` dona do próprio estado em memória, recebendo comandos por canal.
  Não há lock compartilhado no caminho do jogo.
- **Banco fora do caminho quente:** a batalha nunca espera o disco. O estado é
  gravado em checkpoints (fim de batalha, mudança de node, compra, troca), e
  trocas entre jogadores são uma transação Postgres.
- **HTTP:** `/api/health`, autenticação e o build estático do `web/`.
- **WebSocket:** `/ws`, com reconexão por token de sessão.
- **Logs:** `tracing`, em JSON no container.
- **Config:** variáveis de ambiente lidas uma vez na inicialização, num struct
  tipado.

### Cliente

- React para telas, janelas, HUD e menus; SVG para os mapas; CSS para os
  efeitos de batalha (PixiJS só se os efeitos pedirem mais).
- Componentes de UI reutilizáveis em `web/src/ui/` (janela, lista de menu,
  barra, botão, select…); as telas só compõem esses componentes, sem repetir
  marcação.
- O estado de jogo vem do servidor; o cliente guarda só preferências (idioma,
  volume, velocidade de texto).
- Barras ATB interpoladas entre ticks para ficarem lisas a 60 fps.
- A engine em WASM entra só se a previsão local se provar necessária; até lá, o
  cliente apenas anima os eventos do servidor.

### Contas

- **Username e senha**, ambos com **no mínimo 8 caracteres** (username até
  20, senha até 64). Username só com letras e números (`a–z`, `A–Z`, `0–9`;
  sem acento, espaço ou símbolo), único, sem diferenciar maiúsculas.
- Senha guardada só como **hash Argon2id**, nunca em texto.
- **Recovery key:** gerada no cadastro e **mostrada uma única vez**, com botão
  de copiar e aviso para guardar em segurança. No banco fica só o hash dela.
  **Só com ela é possível trocar a senha** (sem ela, a conta não tem
  recuperação). Usar a key gera uma nova, mostrada do mesmo jeito.
- Sessão por cookie `httpOnly` + `Secure` + `SameSite`, válida por 30 dias; também
  vai autenticar o WebSocket quando o Modo História tiver sala própria (o
  sandbox continua aberto, sem conta). Trocar a senha pela recovery key
  derruba todas as sessões.
- Telas: `/signup`, `/login`, `/recover`; a home mostra quem está conectado.
- **Depois do login, o jogador escolhe o modo:** Campaign (Modo História) ou
  Multiplayer (Modo Online; bloqueado, com o motivo visível, até o ponto da
  história que o libera).
- **Cada modo tem o próprio save de posição** (peça, instância, node), mesmo
  sendo o mesmo mapa: andar no Multiplayer não move o jogador na Campaign, e
  vice-versa. A party, os itens e o dinheiro também são por modo (heróis ×
  Personagens Online; ver Modos de jogo).
- Tentativas de login limitadas por username e por IP.
- **E-mail fica para depois** (confirmação de conta, recuperação por e-mail):
  entra quando houver motivo e um provedor SMTP; até lá, nenhum dado pessoal é
  guardado.

### Banco de dados

- Postgres 17 na rede interna do compose — **nunca** na `proxy_net`.
- Migrations SQLx em `migrations/`, aplicadas na inicialização do servidor.
- Inventário com a tag de origem (`untradeable`, `tradeable`, `temporary`) como
  enum do Postgres.
- **Backup desde o primeiro dia:** `pg_dump` diário, retenção de 7 diários + 4
  semanais, fora do volume do banco.

### Traduções (i18n)

- O jogo nasce em **inglês (`en-US`, padrão)**, com **português (`pt-BR`)**
  escolhível nas configurações.
- **Todo texto mostrado ao jogador é uma chave**, nunca uma string no código. O
  servidor manda chaves + parâmetros; o cliente renderiza no idioma escolhido.
- Formato **Project Fluent** (`.ftl`): resolve plural ("1 potion" / "3
  potions") e concordância, que um simples `{chave: texto}` não resolve.
- Chaves derivadas do id do conteúdo: o item `iron-sword` tem
  `item-iron-sword` (nome) e `.description` (descrição).
- `make check` falha se uma chave existe num idioma e não no outro, ou se o
  conteúdo cita uma chave inexistente.
- Chat não é traduzido.

---

## 6. Padrões e guarda-corpos

Objetivo: o projeto tem **um lugar para cada coisa**, e o que sobra de decisões
antigas é **detectado pela máquina**, não pela memória de quem programa.

### Idioma e nomes

- Código, identificadores, ids de conteúdo, comentários, commits e documentação
  técnica: **inglês**. Este `PLAN.md` é a exceção: documento de conversa, em
  português.
- Nomes do jogo (classes, status, itens) também em inglês, traduzidos via
  `locales/pt-BR`.

| Onde | Convenção | Exemplo |
| --- | --- | --- |
| Rust: tipos, traits, variantes de enum | `UpperCamelCase` | `Combatant`, `Status::Distracted` |
| Rust: funções, variáveis, módulos, arquivos | `snake_case` | `apply_damage`, `atb_gauge.rs` |
| Rust: constantes | `SCREAMING_SNAKE_CASE` | `TICK_MS` |
| TS: variáveis, funções | `camelCase` | `selectTarget` |
| TS: componentes React, tipos | `PascalCase` (componente em `PascalCase.tsx`) | `BattleScreen.tsx` |
| TS: demais arquivos | `kebab-case` | `use-socket.ts` |
| Ids de conteúdo | `kebab-case`, únicos por tipo | `iron-sword`, `forest-wolf` |
| Chaves de tradução (Fluent) | `<tipo>-<id>` + atributos | `item-iron-sword`, `.description` |
| Tabelas e colunas Postgres | `snake_case`, tabelas no plural | `recruits`, `created_at` |
| Mensagens do protocolo (`type`) | `snake_case` | `battle_command` |
| Commits | Conventional Commits | `feat(engine): add distracted status` |

### Boas práticas (sem overengineering)

- **Newtypes para ids** (`HeroId`, `NodeId`, `ItemId`): impede trocar um id por
  outro.
- **Estados ilegais irrepresentáveis:** enums com dados em vez de combinações de
  booleanos e `Option`s.
- **Erros:** `thiserror` para erros de domínio, `anyhow` só nos binários; sem
  `unwrap()`/`expect()` fora de testes e inicialização.
- **Abstração só com o segundo uso real:** nada de trait, genérico ou camada
  "para o futuro". Duas implementações concretas justificam uma abstração; uma
  não.
- **`unsafe`: evitar ao máximo.** O workspace declara `unsafe_code = "deny"`.
  Se um caso realmente exigir (ex.: uma FFI ou uma otimização medida que não
  tem alternativa segura), só entra com:
  1. `#[allow(unsafe_code)]` no menor escopo possível (um bloco, nunca um
     módulo inteiro);
  2. comentário `// SAFETY:` explicando quais invariantes garantem que aquilo é
     correto (o lint `clippy::undocumented_unsafe_blocks` barra bloco sem ele);
  3. um ADR em `docs/decisions/` explicando por que foi necessário, quais
     alternativas seguras foram tentadas e por que falharam;
  4. o `unsafe` encapsulado atrás de uma função segura, com testes (e Miri,
     quando aplicável).
- TS em modo estrito, com `noUncheckedIndexedAccess`.

### Utils

- Funções genéricas ficam em **`crates/utils`** (Rust) e **`web/src/utils/`**
  (TypeScript), um arquivo por tema, com nomes descritivos.
- **Antes de criar uma função, olhar a pasta utils** e reutilizar ou estender o
  que existe; nunca duas funções fazendo a mesma coisa.
- Critério (o usual na literatura): pequena, pura, sem conhecimento do jogo, e
  usada em mais de um lugar ou uma operação geral conhecida. Regra de jogo fica
  no seu módulo, mesmo curta.
- Documentação obrigatória com descrição, funcionamento e **exemplo de uso**
  (doctest no Rust, `@example` no TypeScript); o `make check` reprova sem isso.
- Testadas: doctests no Rust, Vitest no TypeScript.

### Um lugar para cada coisa

- O `CLAUDE.md` do projeto mapeia onde mora cada conceito (ex.: "status de
  batalha: `crates/engine/src/status.rs`") e é atualizado na mesma mudança que
  cria ou move um conceito.
- Antes de criar arquivo, função ou tipo novo, procurar se já existe.

### Comentários

- Comentário explica **por quê**, nunca o quê, nem o histórico ("antes era X").
- Histórico de decisões vai para `docs/decisions/`; o design atual, para o
  `PLAN.md`.
- Exemplos em doc comments do Rust são compilados e testados (doctests).

### Documentação gerada (rustdoc)

- Itens públicos documentados com `///` e cada módulo com `//!` (o que é, por
  que existe, como se encaixa). O lint `missing_docs` cobra isso em todo o
  workspace.
- Links entre itens no formato `` [`Combatant`] ``: um link quebrado (item
  renomeado ou removido) falha no `make check`.
- `make docs` gera e abre a documentação do projeto inteiro, incluindo itens
  privados, como um site navegável e pesquisável.

### Testes

- Testes unitários no mesmo arquivo do código (`#[cfg(test)] mod tests`): apagou
  o código, o teste vai junto.
- Testes de engine por **replay**: seed + comandos → eventos esperados.
- Teste existe para um comportamento atual. Comportamento removido = teste
  removido. Teste ignorado ou pulado não passa no `make check`.

### Mudança de decisão

Quando uma decisão muda, **a mesma alteração** remove código, testes, conteúdo,
chaves de tradução e comentários antigos, registra um ADR em `docs/decisions/` e
atualiza o `PLAN.md` e o `CLAUDE.md`.

### `make check` — tudo precisa passar

| Alvo | Ferramentas |
| --- | --- |
| Rust | `cargo fmt --check`, `cargo clippy -- -D warnings` (código morto vira erro), `cargo test`, `cargo machete` (dependências não usadas) |
| Frontend | `tsc` estrito, oxlint, Prettier, **knip** (arquivos, exports e dependências sem uso), paridade de chaves entre `en-US` e `pt-BR` |
| Protocolo | Os tipos TS gerados estão atualizados (gerar de novo não muda nada) |
| Conteúdo | `content-check`: schema, referências entre ids, chaves de tradução nos dois idiomas |
| SQL | `cargo sqlx prepare --check` (entra junto com a primeira query) |
| Testes pulados | Nenhum `#[ignore]`, `.skip`, `.only` ou `.todo` |
| Documentação | `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items` (links quebrados e docs faltando viram erro) |

Um hook do Claude Code (`.claude/settings.json`) roda o `make check` ao fim de
cada tarefa e não deixa encerrar com ele falhando. Vale para sessões do Claude
Code abertas **dentro de `rpg/`**.

### Ambientes de teste (Sandbox)

Cenários isolados para testar uma coisa de cada vez — como as salas vazias de
teste de combate de estúdios de jogos —, sem passar pela história nem afetar o
jogo.

- **Mesmo código do jogo:** um cenário só define o estado inicial; engine,
  servidor e tela são os de verdade. O que funciona no sandbox funciona no jogo.
- **Cenários como dados**, em `sandbox/` (fora de `content/`, nunca referenciados
  pelo jogo):

  | Cenário (exemplo) | Testa |
  | --- | --- |
  | `battle-basic` | 3v3 simples: ATB, comandos, dano |
  | `ambush-player` / `ambush-enemy` | Emboscadas e o status Distracted |
  | `atb-speeds` | Combatentes com Agility muito diferente, Haste/Slow |
  | `status-showcase` | Cada status aplicado de uma vez |
  | `boss-phases` | Troca de tabela de IA por fase de HP |
  | `map-fog` | Instância pequena com fog of war e trilhas bloqueadas |
  | `travel-mount` | Viagem de montaria, desmonte em peça oculta |

- **Cada cenário fixa:** party, inimigos, seed, ATB e status iniciais, e opções
  de teste (party invencível, MP infinito, velocidade do tempo).
- **Ferramentas de debug na tela:** pausar e avançar tick a tick, painel com ATB
  exata, log de eventos, seed atual, aplicar status, derrubar combatente.
- **Acesso:** `localhost:8083/sandbox/<cenário>?seed=42` (`&time=active` troca
  o modo de tempo; o padrão é Wait).
- **Montar batalha** (`/sandbox`, e todo cenário de campanha): antes de
  começar, uma tela escolhe os heróis de cada lado e o level de cada um
  (convidados podem lutar sozinhos), os monstros (cada um no seu level fixo,
  até o limite por lado), a mochila e a abertura (normal ou emboscada de um dos
  lados). "Mudar participantes" volta para a tela com a escolha anterior.
- **Fora da produção por construção:** tudo do sandbox fica atrás da feature
  `sandbox` do Cargo e de uma flag no build do `web/`. A imagem de produção é
  compilada sem ela: o código nem existe lá.
- **Testes e2e:** Playwright abre os cenários com seed fixa e verifica a tela; os
  testes da engine carregam os mesmos arquivos de cenário. `make e2e` roda à
  parte (é mais lento que o `make check`).
- O `content-check` também valida os cenários (ids e referências).

---

## 7. Multiplayer

É o **Modo Online**: party de 3 (4, 6 ou 8 em certas instâncias), formada
por Personagens Online (nunca heróis da história), com o **servidor como única
fonte da verdade**. O cliente só manda intenções ("personagem X usa Fogo no inimigo 2") e desenha o que
o servidor responde.

### Party e controle

- Party padrão: **3 personagens**. Calabouços e raids específicos podem aumentar
  o limite para 4, 6 ou 8 (classe repetida: ver Heróis e Personagens Online).
- Cada jogador controla os **seus** personagens (até 3 logados; na janela da
  party escolhe quais vão).
- Cada jogador escolhe as ações dos **seus** personagens enquanto a ATB deles
  carrega; a ação sai quando ela enche.
- O líder decide o caminho no mapa-múndi e nas instâncias, e conduz os diálogos
  com NPCs.
- A party só pode entrar em regiões que **todos** os membros já liberaram no Modo
  História (é o que equilibra um modo com o outro).
- Se o líder sai ou desconecta, a liderança passa para o próximo na ordem de
  entrada (o segundo, depois o terceiro, …).
- Em lojas, cada jogador age de forma independente, dentro da própria janela da
  loja.

### Chat

Só no Modo Online (desligado no Modo História): canal **global**, canal da
**party**, **mensagem privada** e até **3 canais customizados** por jogador.

### Formar party

1. Um jogador cria a party → recebe um código de 4 letras e um link.
2. Os outros entram pelo link e escolhem quais dos seus personagens logados vão levar.
3. O líder parte.

### Fluxo de uma ação

```
 jogador B                    servidor (10 Hz)                     todos
    │  battle_command ──────▶ valida ─▶ fila do tick seguinte
    │                         step() ─▶ eventos ─────────────────▶ animam
    │                         a cada 1 s: snapshot ──────────────▶ corrigem desvio
```

### Mensagens (`crates/protocol`)

| Direção | `type` | Conteúdo |
| --- | --- | --- |
| C → S | `party_create` / `party_join` | código |
| C → S | `party_pick` | quais dos seus personagens logados vão na party |
| C → S | `battle_command` | personagem, comando, alvos |
| S → C | `party_state` | jogadores, personagens, líder |
| S → C | `battle_tick` | nº do tick + eventos daquele tick |
| S → C | `battle_snapshot` | estado completo (a cada 1 s e ao reconectar) |
| S → C | `battle_ended` | resultado, recompensas |

### Regras de validação (anti-trapaça)

O servidor recusa a ação se: o personagem não é controlado pelo jogador, já tem
uma ação escolhida (precisa cancelar antes) ou já está agindo, falta MP/item, o
alvo é inválido ou está KO, ou o personagem está silenciado. O cliente nunca manda dano, HP ou resultado.

O cliente é tratado como hostil, inclusive o próprio jogador com o console do
navegador aberto (ADR 0009):

- Toda mensagem é um pedido, conferido pelo servidor contra as regras.
- As ferramentas de debug só valem em batalhas do sandbox.
- Só a aba mais recente da conta joga; uma mais antiga é fechada sem gravar,
  para que uma aba aberta antes de uma luta perdida não desfaça a luta.
- O WebSocket só aceita páginas do próprio site (`Origin` igual ao `Host`).
- Mensagens de até 16 KiB, no máximo 60 de uma vez e 30 por segundo depois.
- O cliente só recebe o que o jogador pode saber; a névoa esconde o resto.

### Reconexão e latência

- Reconectando em até **60 s**, o jogador retoma os mesmos personagens e recebe um
  snapshot. Enquanto fora, eles fazem um ataque básico num alvo aleatório quando
  a ATB enche (a regra do modo Ativo).
- Passado o prazo, o controle volta para o líder.
- Tick de 100 ms tolera bem 100–200 ms de ping num jogo de menu; a ação entra no
  tick em que chega ao servidor.
- Modo **Ativo obrigatório** online; não há pausa.
- A latência vem da distância física, não da linguagem. Servidores em outras
  regiões ficam para quando houver jogadores longe que justifiquem.

---

## 8. Infra no my-server

O `rpg/` vive como pasta irmã dos outros serviços, **com repositório git
próprio** — o my-server só guarda o server block do nginx, como já é feito com o
giveaway.

| Item | Valor |
| --- | --- |
| Pasta | `my-server/rpg/` (git próprio) |
| Containers | `rpg_app` (servidor + estáticos), `rpg_db` (Postgres) |
| Porta interna | 3000 (`rpg_app`) |
| Porta local | `127.0.0.1:8083` |
| Redes | `rpg_app`: `default` + `proxy_net`; `rpg_db`: só `default` |
| Volumes | `pgdata` (banco), backups fora dele |
| Subdomínio | `rpg.shiraori-games.com` |

### Mudanças no repositório do my-server

1. `.gitignore`: adicionar `/rpg/`.
2. `nginx/conf.d/13-rpg.conf`:

```nginx
# rpg.shiraori-games.com  →  rpg_app (axum: HTTP + WebSocket no mesmo processo)
server {
    listen 80;
    server_name rpg.shiraori-games.com;

    include /etc/nginx/snippets/comum.conf;

    location / {
        set $alvo rpg_app:3000;
        proxy_pass http://$alvo$request_uri;
        include /etc/nginx/snippets/proxy.conf;
        include /etc/nginx/snippets/timeouts-padrao.conf;
    }

    # WebSocket do jogo: conexão longa. Timeouts próprios, por isso SEM timeouts-padrao.conf.
    location /ws {
        set $alvo rpg_app:3000;
        proxy_pass http://$alvo$request_uri;
        include /etc/nginx/snippets/proxy.conf;
        proxy_connect_timeout 10s;
        proxy_send_timeout 86400s;
        proxy_read_timeout 86400s;
    }
}
```

3. `Makefile`: incluir `rpg` na lista do alvo `rota`.
4. `README.md`: linha na árvore de pastas e na tabela de serviços
   (`rpg` · `127.0.0.1:8083` · `rpg_app` · `rpg`).
5. `make reload` (valida antes de aplicar).

### O que fica com você

- **Cloudflare:** Zero Trust → Networks → Tunnels → shiraori → Routes → Add
  route: hostname `rpg.shiraori-games.com`, Service `http://nginx_proxy:80`.
- Conferir com `make rota` (local) e depois abrindo o subdomínio.

### docker-compose.yml do rpg (esboço)

```yaml
services:
  app:
    build: .
    container_name: rpg_app            # contrato com 13-rpg.conf
    restart: unless-stopped
    env_file: .env
    environment:
      PORT: "3000"                     # contrato com 13-rpg.conf
      DATABASE_URL: postgres://rpg:${POSTGRES_PASSWORD}@db:5432/rpg
    ports:
      - "127.0.0.1:${PORTA_LOCAL:-8083}:3000"
    depends_on:
      db:
        condition: service_healthy
    networks:
      - default
      - proxy_net
    healthcheck:
      # imagem distroless não tem shell nem curl: o próprio binário checa
      test: ["CMD", "/app/rpg-server", "healthcheck"]

  db:
    image: postgres:17-alpine
    container_name: rpg_db
    restart: unless-stopped
    environment:
      POSTGRES_USER: rpg
      POSTGRES_DB: rpg
      POSTGRES_PASSWORD: ${POSTGRES_PASSWORD}
    volumes:
      - pgdata:/var/lib/postgresql/data
    networks:
      - default                        # nunca na proxy_net
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U rpg"]

volumes:
  pgdata:

networks:
  proxy_net:
    external: true
```

Na nuvem, as mesmas imagens sobem em qualquer provedor, com o Postgres virando um
serviço gerenciado.

---

## 9. Roadmap

```
 Fase 0        Fase 1         Fase 2          Fase 3          Fase 4          Fase 5
 Esqueleto ─◆─ Engine     ─◆─ Cliente +   ─◆─ Conteúdo    ─◆─ Multiplayer ─◆─ Polimento
 e padrões     headless       servidor         e progressão    (Modo Online)
```

| Fase | Entrega | Critério de pronto (◆) |
| --- | --- | --- |
| 0. Esqueleto e padrões ✅ | Git local, workspace Rust, `web/`, Dockerfile, compose (app + db), Makefile, `make check` completo, `make docs`, `CLAUDE.md`, hook, backup do banco | `/api/health` respondendo em `localhost:8083`; `make check` verde |
| 1. Engine headless ✅ | ATB, fila, comandos, fórmulas, status (incl. Distracted), emboscadas, IA por regras, PRNG com seed, conteúdo provisório em `content/`, primeiro cenário `sandbox/battle-basic.json` | Testes de replay passando; `make sim` roda uma batalha 3×3 até o fim e dá o mesmo resultado sempre |
| 2. Cliente + servidor ✅ | Sala de um jogador, tela de batalha, barras, menus, alvos, efeitos básicos, modos Active/Wait, i18n `en-US`/`pt-BR`, sandbox com `battle-basic` e ferramentas de debug, primeiro teste e2e | `localhost:8083/sandbox/battle-basic` jogável do início ao fim, nos dois idiomas; e2e verde |
| 3. Conteúdo e progressão ✅ | Contas, save, XP/nível, mapa-múndi com 3 regiões (capítulo 1 de `STORY.md`), cidade, esgoto de 2 níveis com chefe, diálogos, fog of war, missões e quadro, ranks, Game Over e auto save, 14 inimigos e 2 chefes, lojas e equipamento (arte provisória em SVG) | Região jogável do início ao chefe; save sobrevive a recarregar a página |
| 4. Multiplayer | Seleção e criação de personagem, party, controle por jogador, validação, snapshots, reconexão | 3 navegadores em redes diferentes vencem uma batalha juntos via subdomínio; derrubar o Wi-Fi de um por 30 s e ele volta aos mesmos personagens |
| 5. Polimento | Chat e moderação, trocas, balanceamento, sons, mais conteúdo | A definir ao fim da fase 4 |

Publicação em `rpg.shiraori-games.com` (server block, `.gitignore` do my-server,
rota no túnel) só quando você decidir; até lá, tudo roda em `localhost`. Contas
entram quando o jogo sair do sandbox para o Modo História.

---

## 10. Riscos e decisões em aberto

### Riscos

| Risco | Mitigação |
| --- | --- |
| Escopo crescer antes do combate ser divertido | Fases 1–2 só com 1 classe e 2 inimigos; conteúdo só na fase 3 |
| Código duplicado, decisões antigas sobrevivendo, comentários e testes desatualizados | Seção 6: `CLAUDE.md`, `make check` com detecção de código morto, protocolo de mudança de decisão |
| Engine acoplada a rede/banco | Direção de dependências entre crates imposta pelo Cargo |
| Simulação divergir entre cliente e servidor | Só inteiros, PRNG com seed, servidor manda snapshot a cada 1 s |
| Balanceamento demorado | `sim` roda 1000 batalhas e imprime taxa de vitória por party |
| Montar 40–80 instâncias à mão (8–20 nodes cada) | Editor interno (página só de dev) para posicionar nodes, trilhas e bloqueios sobre a geografia |
| Arte inconsistente entre telas | Paleta e biblioteca de peças compartilhadas; nenhum asset fora delas |
| Tradução esquecida | `make check` falha com chave faltando em qualquer idioma |
| Perda de dados de jogadores | Backup diário do Postgres desde a fase 0 |
| Licença de sons | `CREDITS.md` desde o primeiro arquivo |
| Save da história forjado para liberar regiões e itens no Modo Online | Simulação e save da história no servidor (decidido) |
| Chat global sem moderação | Limite de mensagens por minuto, silenciar/bloquear jogador, denúncia, filtro de palavras |

### Decisões em aberto

- [ ] Penalidade por morte (XP, dinheiro, itens?) — decidir mais tarde.
- [ ] Modo Online: o que move o jogo (missões da Guilda, exploração livre, chefes, eventos, outros) — detalhar no futuro.
- [ ] Itens raros encaixáveis em equipamento (estilo cartas do Ragnarok Online): decidir depois do balanceamento.
- [ ] Números de atributos (curvas por classe, pontos por nível dos Personagens Online, tabela de custo, limites de Sources, Poder de cada ação, teto de chance e de dano de crítico): calibrar no simulador.
- [ ] Design visual da Mastery Tree (proposta minha, ajustada jogando).
- [ ] Itens, habilidades e atributos que alteram as chances de emboscada (dos dois lados) — detalhar junto com itens e skills.
- [ ] Nomes em inglês de classes, status, comandos e itens — definir junto com o conteúdo.
- [ ] Golpe especial próprio no lugar do Limit (que foi removido): desenhar uma mecânica nossa.
- [ ] Nome do jogo.
- [ ] **Raças de monstros** (base: as do Tibia, escolhendo as que combinam com o jogo): para que servem em batalha (bônus de habilidades e equipamentos contra uma raça) e na wiki.
- [ ] O resto do capítulo 1 depois do esgoto (`STORY.md`, enredo).
- [ ] Mastery Tree (as 4 classes do capítulo 1 feitas, ADRs 0031 e 0032): as outras 5 classes, os três tipos de reset e o item de reset grátis; runas.
- [ ] Penalidade da ressurreição no Templo, no Multiplayer.
- [ ] Arte de verdade para mapas, nodes, avatares e cenas (hoje: formas SVG provisórias).
- [x] Contas: username e senha próprios, recovery key no cadastro (ver Contas, §5). E-mail e login social ficam para depois.
