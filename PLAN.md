# RPG de turno (ATB) — Planejamento

> 2026-11-17 · rascunho inicial

Um RPG de navegador com batalha por turnos em tempo ativo (ATB), no espírito do
Final Fantasy 7, publicado em `rpg.shiraori-games.com`: Modo História
single-player e Modo Online co-op, com todas as regras rodando no servidor.
O jogo é em inglês (padrão), com tradução para português nas configurações.

**Glossário** — termos do plano e o nome usado no código e no jogo (inglês).

| Termo | Código / jogo | Significado |
| --- | --- | --- |
| Mapa-múndi | `WorldMap` | O mundo inteiro, dividido em peças |
| Peça | `Region` | Uma região do mapa-múndi, de borda arredondada; cada peça tem uma instância |
| Instância | `Instance` | A área de uma peça vista de perto: nodes ligados por trilhas |
| Node | `Node` | Um ponto clicável dentro de uma instância (batalha, baú, NPC, saída, cidade…) |
| Trilha | `Trail` | Ligação tracejada entre dois nodes; pode estar bloqueada (item, quest, evento) |
| Safe zone | `SafeZone` | Zona de instância com 0% de chance de batalha |
| Emboscada | `Ambush` | Ataque de surpresa: ATB entre 60% e 90% para quem embosca; o lado emboscado começa com ATB 0% e **Distraído**. Funciona dos dois lados |
| Distraído | `Distracted` | Status: o próximo golpe recebido causa 150% de dano. Termina ao levar esse golpe ou quando a própria ATB chega a 100%. Visual: avatar virado de costas |
| Modo História | `Campaign` | Campanha single-player com os heróis fixos da história; no menu: **Campaign** / **Campanha** |
| Modo Online | `Multiplayer` | Multiplayer, com Guerreiros recrutados na Guilda; no menu: **Multiplayer** |
| Herói | `Hero` | Personagem fixo da história: classe, habilidades e crescimento definidos pelo jogo |
| Guerreiro recrutado | `Recruit` | Personagem criado pelo jogador na Guilda de Aventureiros, só para o Modo Online |
| Mastery Tree | `MasteryTree` | Grade de habilidades: libera casas vizinhas com pontos de Mastery; a casa dá a permissão, o item/magia ainda precisa ser obtido |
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
| Personagens | Heróis fixos da história | Guerreiros recrutados na Guilda de Aventureiros |
| Party | Até 3 (a campanha começa com 1 e cresce); um NPC da história pode entrar temporariamente e levar a 4 | Máximo 3, sem exceção |
| Classe e habilidades | Fixas por herói, árvore de habilidades fixa | Escolhidas pelo jogador no recrutamento, fixas depois disso |
| Evolução de atributos | Automática, ritmo fixo por classe | O jogador distribui os pontos (mesma escala de poder dos heróis) |
| Jogadores | Só single-player | Co-op |
| Liberação | Desde o início | Após certo ponto da história (por volta do nível 30; detalhar depois) |
| Exploração | Mundo inteiro, conforme a história avança | Só as regiões já liberadas no Modo História |
| Guerreiros por conta | — | Até 15 |
| Itens e dinheiro | Só pode usar itens **Untradeable** | Usa Untradeable e Tradeable; tudo que se ganha no Online nasce Tradeable (inclusive itens de evento) |
| Chat | Desligado | Global, party, mensagem privada e até 3 canais customizados por jogador |
| Mistura | Guerreiros recrutados **não** entram no Modo História | — |

**Untradeable:** tudo que vem da história recebe essa tag — dinheiro, itens,
poções, equipamentos. Item Untradeable não pode ser negociado com outros
jogadores. O Modo História só usa itens Untradeable; o Modo Online usa os dois
tipos.

**Temporário:** exceção rara (manter no mínimo possível). Item com prazo de
validade: não é Tradeable e não pode ser usado no Modo História.

**Escopo**

| | MVP (single-player) | Depois (web, multiplayer) |
| --- | --- | --- |
| Batalha | ATB completo, 3 heróis contra até 4 inimigos | Cada jogador controla 1+ heróis da mesma party |
| Conteúdo | 4 classes, ~11 inimigos, 2 chefes (ver Campanha: capítulo 1) | Mais classes, áreas, equipamentos |
| Progressão | XP e nível, conta e save no servidor | Guerreiros recrutados, trocas entre jogadores |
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
| Mapa-múndi | Ilustração do mundo inteiro (escala de um mapa de SNES), dividido em **peças** de borda arredondada; regiões: floresta, deserto, oceano, praia, montanha, neve, cavernas | Andando a pé, passar por uma peça sempre abre a **instância** dela |
| Mapa da cidade | Visão detalhada da cidade, ainda de cima | Locais clicáveis: Loja de Armas, Loja de Poções, Guilda de Aventureiros, Hotel, Casas, entrada de Calabouço… cada um abre uma janela de interface ou uma cena de diálogo |
| Instância (campo, floresta, calabouço, zona de exploração…) | A área daquela peça do mapa-múndi vista de perto | Pontos ligados por trilhas **tracejadas**, algumas bloqueadas até ter um item, quest ou evento; pontos de batalha, baú, NPC, saída, chefe |
| Cena de diálogo | Fundo do local (interior da casa, caverna, floresta) + avatar do NPC num canto + caixa de diálogo embaixo, estilo visual novel | O avatar do jogador **nunca** aparece; escolhas de resposta na própria caixa |
| Batalha | Party de um lado, inimigos do outro, avatares estáticos; menu embaixo no estilo FF7 (design próprio) | Comandos no menu, por teclado ou mouse; barras de HP/MP/ATB de heróis e inimigos |
| Janelas de menu | Abrem por cima do mapa: Status/Atributos, Habilidades, Inventário, Equipamento | Interface pura; disponíveis fora de batalha |

### Mundo, instâncias e fog of war

**Peças.** O mapa-múndi é dividido em regiões de formato orgânico, com bordas
arredondadas — não peças de quebra-cabeça com encaixes. Cada peça é uma
**instância**. O mundo vai se "montando" conforme o jogador explora.

**Instâncias fixas e coerentes.** Instâncias não são geradas aleatoriamente: são
sempre as mesmas. E o desenho de cada uma **tem que bater** com a área da peça no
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
portas fechadas:

- Primeiro, uma **conversa da party** ainda não vista, se a condição dela vale
  (quem está na party, flags da história). Cada uma acontece **uma vez por
  save**, sem aviso no mapa: é opcional, para desenvolver o caráter e a relação
  dos personagens, e **nunca mexe no enredo**.
- Senão, os **pensamentos do Tauryen** (em itálico). Cada node tem conjuntos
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
  party para sempre (uma de cada; não se vendem). Vêm de baús no caminho ou do
  **Mercado** de Valcrest (Corda 50, Lanterna 150, Pé de Cabra 250) e abrem
  trilhas secretas (`"when": {"tools": [...]}`) para tocas, ravinas, canos e
  cisternas com tesouro.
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
  aberto), modificada por atributos da party (Dexterity, Luck) e por itens e habilidades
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
(Neutro), vermelho crítico, roxo veneno e **uma cor por elemento**. Vento usa o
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
cursor e o custo (MP de magias e técnicas, quantidade de um item). Abre para o
**primeiro herói da lista sem ação escolhida**; o herói que escolhe fica
destacado no campo.

**Grades de Magia, Técnica e Item:** 3 colunas × N linhas, como no FF7. Cada
magia e técnica tem **lugar fixo** para todo herói (ordem em
`content/menus.json`: ofensivas, depois suporte, depois alterações de status);
o que o herói ainda não aprendeu fica como **espaço vazio**, então o jogador
acha sempre o mesmo feitiço no mesmo lugar. Itens seguem a mesma ordem, sem
espaços (só os que estão na mochila). A ordem poderá ser trocada nas
configurações no futuro.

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

**Sons:** cada tipo de ação tem seu efeito sonoro, sintetizado no navegador
(sem arquivos):
- **Golpes:** golpe e crítico, e um som para cada um dos 14 elementos.
- **Efeito do elemento:** Weak e Resist soam junto com o golpe; o Immune soa sozinho, sem golpe.
- **Outros:** errou, status resistido, veneno.
- **Recuperação:** cura de HP e de MP, cada uma com o seu som, e reviver.
- **Ações e fim de luta:** status, guarda, item, nocaute, ação escolhida, vitória e derrota. Opção liga/desliga na tela de batalha (preferência do navegador).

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
agir. A ação escolhida entra numa **fila** e executa em ordem de chegada,
enquanto as outras barras continuam enchendo.

### Ciclo de um combatente

```
            ┌──────────────────────────────────────────────────────┐
            ▼                                                      │
   ┌──────────────┐  barra 100%  ┌──────────┐  comando  ┌─────────┐ │ animação
   │  Carregando  │ ───────────▶ │  Pronto  │ ────────▶ │ Na fila │ │ termina,
   │ (barra enche)│              │ (escolhe)│           └────┬────┘ │ barra = 0
   └──────────────┘              └──────────┘                │      │
          ▲                                          vez dele │      │
          │ Sono acaba / revive                              ▼      │
   ┌──────────────┐                                    ┌──────────┐ │
   │  Parado      │ ◀─── Sono, Stop, KO ─────────────  │Executando│─┘
   └──────────────┘                                    └──────────┘
```

Só uma ação executa por vez (a fila é global); as barras não param durante a
animação no modo Ativo.

### Barra ATB

```
ganho por tick = BASE × (min(Dexterity, 255) + 155) / 205 × mod_status
```

- `BASE = 1,25%` → Dexterity 50 enche a barra em **8 s**; Dexterity 100, em
  ~6,5 s; Dexterity 1, em ~10,6 s. **Teto: Dexterity 255 enche em 4 s**, e nada
  acima disso acelera mais (com Haste, 2 s). Vale igual para heróis e inimigos:
  tempo de sobra para decidir sem a batalha arrastar.
- `mod_status`: Haste = 2, Slow = 0,5, Stop/Sono = 0, normal = 1.
- Ao agir, a barra volta a 0.
- **A ação é escolhida a qualquer momento enquanto a ATB não está cheia**, e
  executa quando ela enche (entra na fila de ações). Para trocar de ação é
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
| Técnica | Habilidade física da classe (Provocar, Roubar, Golpe Gêmeo…) | MP ou cooldown |
| Item | Poção, Éter, Antídoto, Pena da Revivência | Item do inventário |

**Itens de missão** (`content/world/quest-items.json`) são outra coisa: a
party os carrega até uma cena os tomar (Lyra entrega as Pílulas de Cura a
Garrick). Não entram na batalha, não se usam nem se vendem; um monstro pode
deixá-los ao cair (sempre), e a janela da party os lista ao lado das
ferramentas.

A **Pena da Revivência** traz um aliado nocauteado de volta com **15% do HP
máximo** e o MP que ele tinha quando caiu (cair não gasta MP).

**Não existe o comando Defender.** Defender virou **Guarda**, uma técnica
**passiva**: cada golpe físico recebido tem **15% de chance (+1% a cada 10 de
Sorte)** de ser defendido, causando metade do dano (só o som avisa; não há
texto na tela). Não vale dormindo nem Distraído. Nem todo herói tem: ela será
desbloqueada na **Mastery Tree** (ainda não existe; por enquanto nenhum herói
tem). Alguns monstros a têm como **técnica ativa com duração** (Postura de
Guarda: status Guarda por 120 s), como Grosk Dente-Quebrado (o chefe hobgoblin) abaixo de metade do HP.

**Identificar** (técnica, alvo único, 0 MP; todo herói nasce sabendo) e
**Sentido Sobrenatural** (magia, todos os inimigos, **10 MP por alvo**; ainda
sem quem aprenda) revelam os **atributos**, as fraquezas, resistências e
imunidades do alvo: ele ganha o status **Analisado** até o fim da batalha. Sem
isso, nem o jogador nem os Gambits sabem nada disso de um inimigo (só o HP e
os status, que aparecem na tela).

**Prévia no alvo:** enquanto o jogador mira (cursor num alvo), aparece sobre
o alvo o que a ação faria: faixa de dano `59~80` (com a chance de acerto de um
golpe físico), cura `+500 HP`, MP, HP ao reviver ou a chance de um status. Em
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
| Strength | Attack = Strength + arma |
| Dexterity | Velocidade da ATB, acerto e esquiva |
| Vitality | Defense = Vitality + armadura |
| Magic | Magic Attack, força de cura |
| Spirit | Magic Defense = Spirit + armadura |
| Luck | Chance de crítico, resistência a status, roubo |

- **HP** (até 9999 para heróis; monstros e chefes podem passar disso, até
  999.999, mas o dano de um golpe segue limitado a 9999) e **MP** (até 999)
  crescem pela curva da classe, não por pontos.
- **Heróis da história:** curvas fixas por classe, sem aleatoriedade.
- **Guerreiros recrutados:** pontos para distribuir a cada nível, com **custo
  crescente** (estilo Ragnarok Online): subir um atributo custa mais quanto mais
  alto ele já está, o que impede jogar tudo num atributo só. O total por nível é
  calibrado para que um recruta no nível 99 tenha a mesma soma de atributos que
  um herói.
- **Sources** (itens que dão +1 permanente num atributo, como no FF7): só no
  **late game, depois do nível 99**, e com **limite** por atributo e total,
  calculado para não repetir o "farm até 255 em tudo" do FF7. É uma atividade a
  mais para o fim do jogo.

### Dano

Estrutura do FF7, em aritmética inteira:

```
físico   base = Attack + ⌊(Attack + Nível) / 32⌋ × ⌊(Attack × Nível) / 32⌋
mágico   base = 6 × (Magic Attack + Nível)
dano     = Poder × (512 − Defesa) × base / (16 × 512)
         × variação 85%..115% × elemento × crítico
final    = dano × 150% se o alvo está Distraído   (aplicado por último)
         → limitado a 9999
```

- **Poder:** força da ação (ataque normal = 16; magias e habilidades com valores
  próprios).
- **Defesa** (Defense ou Magic Defense) vai de 0 a 511; 512 seria imunidade, e
  equipamento e status respeitam esse teto.
- **Variação:** cada golpe sorteia entre **85% e 115%** do resultado da
  fórmula, então a faixa cresce com o dano (70 → 59~80; 700 → 595~805).
  Cura não varia.
- **Elemento:** pela tabela elemental (abaixo, "Elementos").
- **Ordem:** o dano é calculado por inteiro (incluindo elemento e crítico) e,
  **por último**, recebe o multiplicador de 150% do Distraído. Os dois se
  acumulam de forma multiplicativa: crítico base 130% × Distraído 150% =
  **195%**. O teto de 9999 vale sobre o resultado final.
- **Crítico:** dano base 130%, aumentado por equipamento (e, no futuro, talvez
  cartas). Chance a partir de Luck, nível do atacante contra o do alvo, e bônus
  da arma; fontes de crítico em equipamento têm teto (sem empilhar como o
  Luck Plus do FF7).
- **Cura:** `Poder × 22 + (Nível + Magic) × 6`, sem defesa.
- **Acerto (ataques físicos):**
  `precisão da arma + (Dexterity do atacante − Dexterity do alvo) / 4 − esquiva do alvo`,
  entre **25% e 100%**. Precisão padrão da arma: 95%; esquiva vem de armadura e
  escudo. Alvo **Distraído ou dormindo não esquiva**. O crítico só é sorteado
  depois do acerto; ataques em área sorteiam por alvo.
- **Magias de dano, cura e itens sempre acertam.**
- **Status hostis:** `precisão do status − Luck do alvo / 4`, entre **5% e
  100%**. Imunidade é absoluta e separada. Status benéficos em aliados sempre
  funcionam.
- **Na tela:**
  - **Miss**: ataque físico errou.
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
- **PvP (futuro):** redução de dano em % entre jogadores, para que 9999 de HP
  faça sentido.
- Mínimo de 1 de dano. **Tudo em inteiros** (porcentagens em pontos-base, ex.:
  2,5% = 250/10000) para a simulação ser determinística.

### Status

Veneno (−5% HP a cada 3 s), Sono (barra para até levar dano), Silêncio (sem
Magia), Haste, Slow, Barrier (dano físico −50%), Magic Barrier (dano mágico
−50%), Regen, **Guarda** (chance de reduzir à metade cada golpe físico; ver Comandos),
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

**Sem Tempo** (Timeless: a Gravidade zerou a Destreza; a barra ATB congela e a
ação escolhida fica parada no ar, sem poder ser retirada; ainda leva dano e
cura; dura a batalha toda, mesmo depois de cair; a party toda Sem Tempo perde, e
os inimigos todos Sem Tempo é vitória) e **Morte** (Death: a Morte zerou o MP
máximo; cai e não pode ser revivido nesta batalha).

### Elementos

**Tabela elemental** (`crates/engine/src/element.rs`):

| Tier | Elementos | Relações |
| --- | --- | --- |
| 1 | Fogo, Água, Vento, Terra | ciclo: Fogo vence Vento, Vento vence Terra, Terra vence Água, Água vence Fogo |
| 2 | Lava, Gelo, Raio, Sombra, Sagrado, Trevas, Fantasma | Sagrado ↔ Trevas; Fantasma vence Fantasma (ciclo consigo mesmo); os outros, iguais entre si |
| 3 | Vida, Gravidade, Plasma, Morte | Vida ↔ Morte, Gravidade ↔ Plasma |

**Níveis e elementos:**
- Cada elemento tem nível de 1 a 4, com pesos 1, 3, 6 e 10.
- **Quem tem elemento:**
  - Quem não tem elemento é **Neutro 1** (pode chegar a Neutro 4).
  - O elemento do personagem é só de **defesa**. Monstros vão até nível 4.
  - O ataque usa o elemento da magia, ou o da arma (ataque comum e técnicas).
  - Ataques de monstros são Neutros; só magias e técnicas com elemento o têm.

**O multiplicador:** as partes se multiplicam.
- **Nível:** cada ponto de peso acima do alvo soma 25% ao dano; abaixo, divide do mesmo jeito.
  - Fogo 1 contra Água 4: 1 − 10 = −9, então ÷3,25.
- **Relação:**
  - vencer o elemento do alvo dobra;
  - um par (↔) causa +50%, nos dois sentidos;
  - se o elemento do alvo vence o do golpe, o alvo é **imune**, qualquer que seja o nível.
- **Tier:** um tier acima dá +50% (2 sobre 1), +100% (3 sobre 2) ou +150% (3 sobre 1); um tier abaixo divide do mesmo jeito.
- **Mesmo elemento:** o alvo **absorve**, recuperando HP. Quanto maior o nível do golpe, mais ele recupera.
  - Exceção: Fantasma contra Fantasma causa o dobro.
- **Alvo Neutro:** só o nível conta.
- **Ataque Neutro:** sem multiplicador (só os de equipamento).
  - Um alvo **Fantasma é imune a ataques Neutros**: só golpes com elemento o ferem.
- O bônus de equipamento (+20% em Água) multiplica por cima de tudo.
- Exemplo: Plasma 4 contra Terra 1 = 1000 × 3,25 × 2,5 = 8125.

**Tier 3** é reservado a monstros raros e chefes de fim de história; nem os
heróis o aprendem. Cada golpe com dano faz mais:
- **Vida:** quem ataca recupera 100/200/300/400% do dano causado (pelo nível), sem o teto de 9999.
- **Gravidade:** tira 1 de Destreza a cada 120/100/80/60 de dano, acumulando até o fim da batalha; com Destreza 0, o alvo fica Sem Tempo.
- **Morte:** tira 1 de MP e de MP máximo a cada 60/50/40/30 de dano, até o fim da batalha; com MP máximo 0, o alvo cai com Morte.
- **Plasma:** tenta 1, 2, 3 ou 4 status (pelo nível), sem repetir, entre Veneno, Lentidão, Silêncio e Sono.
  - Cada um tem 50% de chance base, mais (Sorte de quem ataca − Sorte do alvo) / 4.
  - Duram 30 s. A lista é provisória.

**MP:** o MP é a força do espírito. Todo ser tem **pelo menos 1 de MP máximo**;
0 de MP máximo é a morte.

**Fontes de elemento do herói** (equipamentos, técnicas, magias e itens; a
regra entra com o primeiro que existir, coisa rara, de fim de jogo ou de áreas
do Multiplayer):
- Uma fonte dá um elemento.
- Os bônus somam níveis, com limite 4 (nunca abaixo de 1).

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
Continuar; a batalha segue correndo; fugir encerra a luta sem XP nem drop e
toca o que a história preparou (`on_escape`). Uma ação pode
ter um **segundo efeito** no mesmo alvo (um golpe que também paralisa; uma
barreira física que também protege de magia) e acertar **N inimigos
aleatórios** (ex.: Cross-cutter, 2 alvos).

O efeito visual do Distraído é o avatar virado de costas: como os avatares são
montados por peças, cada um ganha uma variante "de costas" gerada pelas mesmas
peças (nuca, cabelo, roupa).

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
(nenhum aliado de pé).

Um monstro pode **chamar reforços**: uma técnica traz uma criatura nova para o
lado dele, com HP cheio, enquanto houver menos de N de pé (o próprio
incluído). Ela ocupa o lugar de um aliado caído (a formação não muda) ou um
lugar novo. Criaturas chamadas **não dão XP, Kalds nem drops**: a recompensa
é a do grupo que começou a luta. Um monstro também pode carregar **itens
próprios** (não os da party), usados pelo script.

**Grosk Dente-Quebrado** (chefe hobgoblin, nível 10, 800 HP, com 2 goblins),
em ordem de prioridade:
1. HP abaixo de 30%: toma **Pílulas de Cura em si mesmo** (+250 HP; carrega
   só uma dose, um consumível que só ele tem). Ao cair, não dá drop comum:
   deixa as **Pílulas de Cura de missão**, o suprimento da guarda de Valcrest
   que Lyra entrega a Garrick no relatório.
2. Abaixo de metade do HP, **uma vez por luta**: **Urro da Horda**, 3 Goblins
   de uma vez (até o limite de 5 de pé).
3. A cada **3ª ação**: **Chamar Reforços**, mais um Goblin (nível 2), até 5
   monstros de pé (ele e mais 4). Sem espaço, tenta de novo na ação seguinte.
4. **Sozinho** (nenhum goblin de pé) e com a regra pronta (intervalo de **5
   ações**): **Varredura Brutal**, cerca de 50 de dano físico em todos os
   heróis.
5. Senão: ataque, Golpe Esmagador e, abaixo de metade do HP, Postura de
   Guarda.

### IA dos heróis: Gambits

Quando a engine joga por um herói (auto-batalha, convidados, simulador), ele
segue uma **lista de Gambits em ordem de prioridade**, como no Final Fantasy
XII: cada linha é **quem** (Inimigo, Aliado, Ele mesmo), **quando** (qualquer
um, HP abaixo de X%, HP a partir de X%, MP abaixo de X%, com/sem status,
nocauteado, fraco a um elemento, o líder inimigo, pelo menos N inimigos de pé,
**o mais resistente** do lado dele — maior HP máximo — ou **qualquer um menos
o mais resistente**, a escolta)
e **o quê** (Atacar, uma magia/técnica que conhece, um item).

```ts
// exemplo (Arqueira)
[
  { quem: "Aliado", quando: "nocauteado",        faz: "Pena da Revivência" },
  { quem: "Aliado", quando: "HP < 30%",          faz: "Poção" },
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
- **Um curandeiro por vez:** enquanto um aliado restaura HP (uma cura na fila,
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

### Heróis e Guerreiros recrutados

- **Heróis da história (Modo História):** personagens fixos, cada um com classe
  e Mastery Tree próprias. Os **atributos evoluem sozinhos**, em ritmo fixo
  conforme a classe; a **ordem das casas da Mastery Tree o jogador escolhe**. Um
  NPC da história pode entrar na party temporariamente (até 4 membros).
- **Guerreiros recrutados (Modo Online):** criados na Guilda de Aventureiros.
  Classe escolhida no recrutamento e fixa depois disso. A cada nível, o jogador
  distribui os pontos de atributo — mesma escala de poder dos heróis, só muda a
  customização.

### Mastery Tree

Sistema de habilidades em grade, inspirado no License Board do FF12, com nome e
desenho próprios.

- **Casas em grade:** libera-se uma casa **vizinha** de outra já liberada,
  gastando 1 ponto de Mastery por casa (custos maiores por casa, se o
  balanceamento pedir).
- **Casas visíveis e desabilitadas** (no FF12 ficavam escondidas), para o
  jogador planejar o caminho.
- **A casa só libera; ainda é preciso obter.** Uma casa de magia ou de
  equipamento dá a **permissão** de usar; a magia ou o item ainda precisam ser
  comprados, dropados ou ganhos. Segura a inflação e impede builds que correm
  atrás da magia mais forte cedo (ex.: Ultima no nível 20): magias de alto nível
  vêm de chefes ou de lojas de cidades avançadas na história.
- **Heróis da história:** uma Mastery Tree própria por personagem.
- **Guerreiros recrutados:** uma Mastery Tree única e grande, compartilhada. A
  classe define **dois pontos de partida**: um na área de equipamentos e outro
  na de magias.
- **Contra builds iguais:**
  - **Teto de pontos** (80 no máximo, ver Progressão): ninguém libera a árvore
    inteira; a escolha é o build.
  - **Algumas áreas exclusivas de classe.**
  - **Pouquíssimos pares exclusivos:** casas em que só faz sentido ter uma; liberar
    uma bloqueia a outra.
- **Reset da árvore inteira:** recrutas, com itens especiais de evento; heróis,
  com um NPC específico.
- Validação no servidor: vizinhança, pontos, exclusividades e classe.

### Classes iniciais (rascunho)

| Classe | Papel | Atributos fortes | Técnicas e magias (nível 1 / 5 / 10) |
| --- | --- | --- | --- |
| Guerreiro | Tanque e dano físico | HP, Strength, Vitality | Provocar / Golpe Gêmeo / Quebra-armadura |
| Mago | Dano mágico em área | Magic, MP | Fogo, Gelo, Raio / Fogo em área / Silêncio |
| Clérigo | Cura e suporte | Spirit, Magic, Dexterity | Cura, Barrier / Regen, Esuna / Haste, Reviver |
| Arqueiro | Dano físico à distância, status | Dexterity, Luck, Strength | Tiro Certeiro / Chuva de Flechas (nível 8) / Flecha Venenosa (nível 15: o veneno tira 5% do HP máximo por pulso e derreteria os chefes do capítulo 1) |

O Clérigo não entra cedo na campanha: com o HP baixo do início, a cura dele
é alta demais e o dano baixo não pesa; as poções (+100) bastam até o calabouço.

**Inimigos (MVP):** ~8 tipos em 3 famílias (bestas, mortos-vivos, elementais),
cada um com uma fraqueza elemental e uma regra de IA marcante, mais 1 chefe com 2
fases.

### Campanha: capítulo 1

A história, a linha do tempo, as fichas e o enredo cena a cena estão em
`STORY.md`; aqui fica só a **estrutura** e as **regras de jogo**.

**Mundo:** três regiões em linha, de sul a norte, mais as Planícies a oeste de Valcrest e as Ravinas a oeste de Burrowood.

| Região | Instâncias | Inimigos |
| --- | --- | --- |
| **Brookhollow** (início) | O vilarejo: casa de Tauryen, praça, trigais, moinho, cemitério da colina | Nenhum: a primeira luta é na floresta |
| **Floresta de Burrowood** | A estrada (mais segura), a toca escondida, a nascente, a margem do riacho, o toco velho, o carvalho caído, o mirante, a mata fechada e o **acampamento goblin** de **Grosk Dente-Quebrado** (o chefe hobgoblin; abre quando Lyra entra); a **Ravina**, entrada das Ravinas de Burrowood (precisa da Corda, vendida no mercado de Valcrest); secreto: o **Covil Escuro** (Lanterna), uma instância própria com Hobgoblins comuns, Morcegos e Trolls da Caverna (mais fortes que o resto da floresta), salão e covil com lutas fixas, poço de descanso no meio e tesouro no fim | Goblin, Goblin Arqueiro, Goblin Xamã (níveis 2–5), Lobo da Floresta, Saqueador; chefe **Hobgoblin** (nível 10, com 2 goblins) |
| **Valcrest** (cidade de fronteira) | A cidade (Guilda, quadro de missões, Arsenal, Boticário, Mercado, Pousada, Templo; lojas de Magias e Técnicas, Taverna e Castelo fechados por ora; na chegada com Lyra, só o posto do exército até o relatório: ela avisa ao tentar outro caminho) e o **Esgoto de Valcrest**, 2 instâncias subterrâneas (guardas barram a entrada até a caçada aos ratos começar) | Nível 1 (Bronze, 6–9): ratos, gosma, barata; nível 2 (Prata iniciante, 14–18): rato mutante, sanguessuga, rastejador; chefe **Lich Ferido** (nível 56, atributos −65%, 2000/14000 HP), com dois Zumbis. Esgoto 1: depósito (Pé de Cabra), tanque de transbordo, sala das goteiras e o **cano antigo** secreto (Pé de Cabra). Esgoto 2: casa de bombas, galeria alagada, a **parede quebrada** (zona segura, sem monstros), descanso no meio do nível, a secreta **cisterna escura** (Lanterna) e a **grade enferrujada** (Pé de Cabra, só depois do Lich; antes, um lembrete do objetivo) que leva às **Galerias Gradeadas** (Morcegos do Esgoto, Gosmas Ácidas, Troll do Esgoto; altar de descanso no meio, tesouro no fim). Um **Rio Subterrâneo** secreto liga as Galerias ao Covil Escuro da floresta, nos dois sentidos; como o esgoto fecha depois do Lich, o rio é a entrada das Galerias, e só abre **depois do Lich e de uma quest futura** (investigar a passagem secreta do Covil, flag `den-passage-quest`), que ainda não existe. Encontros no esgoto: média de ~2 monstros, grupos de 4 raros; ratos deixam Poções |
| **Planícies de Valcrest** (oeste da cidade) | Entrada pelo **portão oeste** de Valcrest (os guardas barram até a missão das ervas: alguém importante está chegando). O **rio** ao sul, com 4 nodes seguindo para oeste (a margem das ervas entre eles); a **bifurcação** no centro, com saídas para oeste e noroeste (cidades futuras; fechadas: "Ainda tenho negócios em Valcrest"); ao norte/nordeste a entrada do **pântano** (fechada durante a missão: "O rio fica para o sul"; a instância vem depois) | 3 tipos de rio (crocodilo e outros) e 4 de campo, níveis ~14–18; o **Elemental da Água** (nível 33) vem com a história |
| **Ravinas de Burrowood** (entrada no node Ravina da floresta, com Corda) | 18 nodes subindo: a trilha se divide em 2 ramos, um deles em mais 2, e o mais longo fecha um círculo; o **ninho** no alto (sempre aberto; a Harpia só aparece nele durante a caça); descanso no meio, baús | 6 tipos, níveis 19–28, mais fortes conforme se sobe; chefe **Harpia de Prata** (nível 28, 5600 HP, sozinha, imune a Terra): Splendid Barrier (Barrier + Magic Barrier 60 s, renova 3 turnos depois de acabar), Harpie Shriek (Silêncio em todos, 30 s), Flight (Voo 120 s aos 70% e aos 30% do HP, renovando), Cross-cutter (2 alvos, só voando, a cada ~3 turnos), Thunderous Feather (Raio num alvo + Paralisia 15 s), Vendaval Cortante (Vento em todos + Slow 15 s, uma vez, com HP ≤ 20%) |

As **Catacumbas** (sob o castelo; Platina a Diamante) aparecem só como "???"
no salão do esgoto; a instância vem depois.

**Instâncias futuras (rank Ouro):** o **Pântano** (ao norte das Planícies), a
**gruta da floresta com o rio subterrâneo** e a **entrada secreta do esgoto**
de Valcrest. **Cenas e mecânicas pendentes** da continuação (depois das fichas
dos irmãos Ashby, em `STORY.md`): conselho de Delia e a regra de subir de rank,
a coleta de ervas (2–4 por coleta, cada uma com uma batalha sem emboscada;
chuva a partir de 6), o Elemental da Água (só dano mágico, Focus, fuga com
timer de 15 s ao perder 30% do HP), o quarto na Guilda e o pesadelo, e a caça
da Harpia de Prata.

**Heróis e convidados:**

| Quem | Classe | Na party |
| --- | --- | --- |
| **Tauryen** | Guerreiro | Desde o início, nível 1 |
| **Lyra** | Arqueira | De Burrowood (entra no nível 3) até o relatório em Valcrest; volta no esgoto |
| **Cabo Merrick** | Guarda (Cover) | Convidado no esgoto, nível 20 |
| **Tobin** | Soldado | Convidado no esgoto, nível 10 |

**Equipamento:** três slots por herói: **Arma**, **Armadura** e
**Acessório** (amuletos, anéis, capas). Um equipamento pode aumentar o dano de
um elemento (a capa de Rain: +20% em Raio; o Amuleto de Água: +20% em Água).
Monstros podem deixar equipamento.

**Missões de coleta:** um node de coleta (ex.: a margem das ervas) só
funciona com a missão ativa; cada coleta sorteia uma quantidade (ex.: 2–4) e
traz uma batalha (sem emboscada); o que foi colhido só conta se a batalha for
vencida. Uma missão pode começar já com progresso (a caçada dos irmãos chega
em 5/15).

**Lutas de node com condição:** um node de batalha pode ter `when`; fora
dela o lugar fica aberto, sem a luta (a Harpia de Prata no ninho só durante a
caça).

**Céu:** a história muda o céu do mapa (limpo, chuva, noite e chuva); o mapa
mostra a chuva e o escuro. À noite, as saídas da cidade fecham por flag: os
portões sul e oeste devolvem o jogador para dentro (um node pode ter vários
eventos de chegada; vale o primeiro cuja condição vale), e o esgoto segue
fechado.

**Convidados usam a própria bolsa**, nunca a mochila do jogador: cada um
entra em toda batalha com os itens dele, renovados a cada luta (Merrick: 3
Poções, 1 Superpoção, 1 Pena da Revivência; Tobin: 3 Poções, 1 Antídoto).

**Regras do capítulo (implementação)** — valores iniciais, calibrados no
simulador:

- **Mundo em dados:** `content/world/` descreve regiões, instâncias, nodes,
  trilhas, monstros, heróis, diálogos, lojas e missões; nada de história no
  código.
- **Nodes:** caminho, saída, batalha fixa (uma vez), chefe, baú (uma vez), NPC,
  loja, templo, **pousada** (cura pagando) e **lugar fechado**; um NPC pode
  ter um **mural de missões** (o da Guilda fica no próprio node da Guilda:
  botão "Ver missões", tecla B) (uma porta trancada, uma loja que ainda não abre; o nome pode ser
  "???"). Um node pode disparar uma cena ao chegar. Trilhas e nodes podem
  exigir ou proibir **flags** da história.
- **Encontros ao andar:** cada trilha tem chance de 0–100% e uma lista de
  **grupos fixos** (combinações escolhidas à mão, com peso), montados pelo
  nível médio da área: monstros fortes vêm em número limitado (ex.: no máximo
  1 Goblin Xamã, 1 Saqueador ou 1 Rastejador por batalha). Só entram grupos de
  **até 3 inimigos**, ou até o tamanho da party quando ela é maior (party de
  4: grupos de 4). 5% dos encontros são emboscada inimiga; em batalhas fixas o
  jogador pode tentar **Emboscada** (efeito em 20%).
- **Furtar** (Saqueador): chance de `40% + (DES dele − DES do alvo) + 3 ×
  (nível dele − nível do alvo)`, entre 5% e 80%, de levar 1 item aleatório da
  mochila; o item furtado aparece sobre quem foi roubado ("Furtado: Poção").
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
- **Missões:** "mate N monstros destes tipos". O quadro da Guilda só oferece
  missões do **rank do jogador ou abaixo**; a história também pode dar uma
  missão. O contador pode disparar uma cena no meio do caminho; ao completar,
  paga em Kalds. Na tela: o **objetivo de campanha** no topo e as missões
  abaixo, com o progresso.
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
- **Equipamento:** arma e armadura por herói (acessório fica para depois).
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
  **versão do conteúdo** (`epoch` em `start.json`) recomeça do zero.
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
    ao vê-lo numa loja.
  - **Ações:** as que algum herói da party conheceu, mais as dos monstros e
    itens já liberados.
  - **Batalha** (status e elementos): tudo liberado desde o começo.
  - O que o jogador conhece fica no progresso compartilhado da conta; o Game
    Over não o tira.
- **Wiki completa** (`/sandbox/wiki`, só nas builds com sandbox): tudo o que
  o conteúdo tem, para o autor.
- **Formato** (inspirado nas wikis de Tibia):
  - **Lista de monstros:** uma tabela com nome, nível, rank, HP, XP e elemento.
  - **Página de cada monstro** (`…/monsters/<id>`):
    - caixa de informações ao lado (rosto, números, elemento, atributos);
    - dano recebido por elemento (golpe de nível 1, barra na cor do elemento, %, Imune ou Absorve);
    - imunidades, habilidades e comportamento (o script);
    - onde aparece;
    - loot (chance e raridade: Comum ≥30%, Incomum ≥15%, Semi-raro ≥5%, Raro ≥2%, Muito raro abaixo).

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
| Base | 1 a 99 | Atributos (heróis: automático; recrutas: pontos para distribuir) |
| Mastery | 0 a 75 | 1 ponto de Mastery Tree; a cada 15 níveis de Mastery, +1 ponto de bônus |

- Total máximo: 75 + 5 bônus (níveis de Mastery 15, 30, 45, 60 e 75) = **80
  pontos** de Mastery Tree.
- No nível base 99 o personagem para de ganhar experiência de base e passa a
  ganhar só de Mastery, até o Mastery 75.
- Monstros e missões dão experiência de base e de Mastery.
- Meta de balanceamento: ao chegar no nível base 99, o personagem está por volta
  do Mastery 60–63; os últimos pontos vêm depois.
- Equipamento em 3 slots (arma, armadura, acessório), sem crafting no MVP.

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
  - **uma vez por conta**, e a conta só tem 1;
  - não cai se a conta já tem o item, mesmo que ele tenha vindo de troca no Multiplayer.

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
  vice-versa. A party também é por modo (heróis × Guerreiros recrutados);
  itens Untradeable continuam valendo nos dois modos (ver Modos de jogo).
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
  | `atb-speeds` | Combatentes com Dexterity muito diferente, Haste/Slow |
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

É o **Modo Online**: party de no máximo 3, formada por Guerreiros recrutados
(nunca heróis da história), com o **servidor como única fonte da verdade**. O
cliente só manda intenções ("Guerreiro X usa Fogo no inimigo 2") e desenha o que
o servidor responde.

### Party e controle

- Party padrão: **3 Guerreiros**. Calabouços e raids específicos podem aumentar
  o limite para 4, 6 ou 8.
- O **líder** decide quantos Guerreiros cada jogador controla (mínimo 1 por
  jogador).
- Cada jogador escolhe as ações dos **seus** Guerreiros enquanto a ATB deles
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
2. Os outros entram pelo link e escolhem quais Guerreiros recrutados vão levar.
3. O líder distribui o controle e parte.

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
| C → S | `party_assign` | Guerreiro → jogador (só o líder) |
| C → S | `battle_command` | Guerreiro, comando, alvos |
| S → C | `party_state` | jogadores, Guerreiros, líder |
| S → C | `battle_tick` | nº do tick + eventos daquele tick |
| S → C | `battle_snapshot` | estado completo (a cada 1 s e ao reconectar) |
| S → C | `battle_ended` | resultado, recompensas |

### Regras de validação (anti-trapaça)

O servidor recusa a ação se: o Guerreiro não é controlado pelo jogador, já tem
uma ação escolhida (precisa cancelar antes) ou já está agindo, falta MP/item, o
alvo é inválido ou está KO, ou o Guerreiro está silenciado. O cliente nunca manda dano, HP ou resultado.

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

- Reconectando em até **60 s**, o jogador retoma os mesmos Guerreiros e recebe um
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
| 4. Multiplayer | Guilda e Guerreiros recrutados, party, controle por jogador, validação, snapshots, reconexão | 3 navegadores em redes diferentes vencem uma batalha juntos via subdomínio; derrubar o Wi-Fi de um por 30 s e ele volta aos mesmos Guerreiros |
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
- [ ] Números de atributos (curvas por classe, pontos por nível dos recrutas, tabela de custo, limites de Sources, Poder de cada ação, teto de chance e de dano de crítico): calibrar no simulador.
- [ ] Design visual da Mastery Tree (proposta minha, ajustada jogando).
- [ ] Itens, habilidades e atributos que alteram as chances de emboscada (dos dois lados) — detalhar junto com itens e skills.
- [ ] Nomes em inglês de classes, status, comandos e itens — definir junto com o conteúdo.
- [ ] Golpe especial próprio no lugar do Limit (que foi removido): desenhar uma mecânica nossa.
- [ ] Nome do jogo.
- [ ] O resto do capítulo 1 depois do esgoto (`STORY.md`, enredo).
- [ ] Mastery tree, e as lojas de Magias e de Técnicas que dependem dela (hoje fechadas); runas.
- [ ] Penalidade da ressurreição no Templo, no Multiplayer.
- [ ] Arte de verdade para mapas, nodes, avatares e cenas (hoje: formas SVG provisórias).
- [x] Contas: username e senha próprios, recovery key no cadastro (ver Contas, §5). E-mail e login social ficam para depois.
