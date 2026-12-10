# Habilidades da Mastery Tree: nomes, o que cada uma é no mundo do jogo
# (`.description`, sem números), seus números e regras, um por linha
# (`.stats`, em verde) e, nas que sobem um efeito por nível, esse efeito.

## Warrior

skill-blade-mastery = Maestria de Lâminas
    .description = Anos de adaga e espada deixam cada corte mais certeiro e mais fundo.
    .stats =
        Só adagas e espadas
        Dano +{ $percent }%
        Precisão +{ $accuracy }
    .effect = +{ $percent }% de dano, +{ $accuracy } de Precisão
skill-polearm-mastery = Maestria de Hastes
    .description = Longos treinos com a lança ensinam ao corpo o alcance e o tempo da estocada.
    .stats =
        Só lanças
        Dano +{ $percent }%
        Precisão +{ $accuracy }
    .effect = +{ $percent }% de dano, +{ $accuracy } de Precisão
skill-axe-mastery = Maestria de Machados
    .description = Brandir o machado até o peso dele virar parte do braço.
    .stats =
        Só machados
        Dano +{ $percent }%
        Precisão +{ $accuracy }
    .effect = +{ $percent }% de dano, +{ $accuracy } de Precisão
skill-impact-mastery = Maestria de Impacto
    .description = Treina o braço a pôr o corpo inteiro atrás de cada golpe de impacto.
    .stats =
        Só maças, soqueiras e cajados neutros
        Dano +{ $percent }%
        Precisão +{ $accuracy }
    .effect = +{ $percent }% de dano, +{ $accuracy } de Precisão
skill-true-strike = Golpe Certeiro
    .description = Um golpe tão bem mirado que nenhum inimigo consegue escapar dele.
    .stats =
        Nunca erra
        Ignora Esquiva
skill-size-reading = Leitura de Porte
    .description = Ensina o olho a ajustar qualquer arma a qualquer inimigo, grande ou pequeno.
    .stats =
        Qualquer arma, qualquer inimigo
        Penalidade de tamanho −{ $points } pontos
    .effect = penalidades de tamanho { $points } pontos menores
skill-smashing-blow = Golpe Esmagador
    .description = Um golpe pesado e esmagador que pode deixar o inimigo zonzo.
    .stats =
        Chance de Atordoar { $percent }%
        Atordoamento { $seconds } s
    .effect = +{ $seconds } s de atordoamento
skill-master-art = Arte do Mestre
    .description = O golpe do mestre de armas, em que cada ano com a arma em mãos aparece.
    .stats =
        Poder +{ $per } por nível de maestria
        Maestria da arma em mãos
        Ignora o tamanho do inimigo
skill-heavy-strike = Golpe Pesado
    .description = Um golpe forte e simples.
skill-provoke = Provocar
    .description = Provoca um inimigo até ele só ter olhos para o Warrior.
    .stats =
        Chance de Provocar { $percent }%
        Provocado { $seconds } s
        Passa por cima de Proteção
    .effect = +{ $seconds } s
skill-iron-skin = Pele de Ferro
    .description = Endurece o corpo até os golpes resvalarem na pele calejada.
    .stats =
        Defesa +{ $percent }%
    .effect = +{ $percent }% de Defense
skill-twin-cleave = Golpe Gêmeo
    .description = Dois cortes rápidos no mesmo inimigo, um logo atrás do outro.
skill-armor-break = Quebra-Armadura
    .description = Um golpe mirado na armadura do inimigo, rachando-a para os próximos golpes entrarem mais fundo.
    .stats =
        Chance de Break { $percent }%
        Break −6% de Defesa por acúmulo
        Até 5 acúmulos
        Dura a batalha inteira
skill-battle-cry = Grito de Guerra
    .description = Um grito de guerra que inflama o espírito de luta.
    .stats =
        Dano físico +{ $percent }%
        Dura { $seconds } s
    .effect = +{ $percent }% a mais de dano físico
skill-devastating-blow = Golpe Devastador
    .description = O golpe mais pesado do Warrior, desferido com o corpo inteiro.
    .stats =
        Ignora Guarda e Barreira
skill-elemental-cut = Corte Elemental
    .description = Um corte que leva o elemento da arma.
    .stats =
        Magia soma ao poder
        Exige arma elemental
skill-elemental-affinity = Afinidade Elemental
    .description = Afina o corpo com o elemento da arma, que passa mais forte por cada golpe.
    .stats =
        Dano do elemento da arma +{ $percent }%
    .effect = +{ $percent }% de dano do elemento da arma
skill-elemental-charge = Investida Elemental
    .description = Uma investida forte envolta no elemento da arma.
    .stats =
        Magia soma ao poder
        Exige arma elemental
skill-elemental-ward = Guarda Elemental
    .description = Conviver com o elemento da arma ensina o corpo a resistir a ele.
    .stats =
        Dano recebido do elemento da arma −{ $percent }%
    .effect = −{ $percent }% de dano recebido do elemento da arma
skill-discipline = Disciplina
    .description = O treino constante da mente aprofunda a reserva de energia interior.
    .stats =
        MP máximo +{ $percent }%
    .effect = +{ $percent }% de MP máximo
skill-cutting-wave = Onda Cortante
    .description = Brande a arma e lança pelo ar uma onda do elemento dela contra um inimigo distante.
    .stats =
        Alcança inimigos voando
        Exige arma elemental
skill-resonant-blade = Lâmina Ressonante
    .description = Um golpe cujo elemento ressoa contra um inimigo fraco a ele.
    .stats =
        Dano contra fraqueza +{ $percent }%
        Exige arma elemental
    .effect = +{ $percent }% a mais contra fraqueza
skill-elemental-tempest = Tempestade Elemental
    .description = Uma tempestade de golpes do elemento da arma, caindo em inimigos ao acaso.
    .stats =
        Alvos ao acaso, talvez repetidos
        Exige arma elemental
skill-disarm = Desarmar
    .description = Um golpe na mão armada do inimigo que tira a força dos ataques dele.
    .stats =
        Chance de Fraqueza { $percent }%
        Dano físico do inimigo −20%
        Fraqueza { $seconds } s
    .effect = +{ $seconds } s de fraqueza
skill-onslaught = Investida
    .description = Um golpe em arrancada que deixa o Warrior já partindo para o próximo.
    .stats =
        Barra recomeça em { $percent }%
    .effect = barra recomeça +{ $percent }% mais cheia
skill-battle-vigor = Vigor de Batalha
    .description = O treino duro forma um corpo que aguenta mais castigo antes de cair.
    .stats =
        HP máximo +{ $percent }%
    .effect = +{ $percent }% de HP máximo
skill-counterattack = Contra-ataque
    .description = Condiciona a mente a sempre retribuir o atacante com um golpe quando for atacado.
    .stats =
        Contra-ataque +{ $percent }%
    .effect = { $percent }% de chance
skill-elemental-seal = Selo Elemental
    .description = Marca um inimigo para o elemento da arma do Warrior entrar mais fundo nele, venha de quem vier.
    .stats =
        Dano do elemento da arma +{ $percent }%
        De qualquer atacante
        Marca { $seconds } s
        Exige arma elemental
    .effect = +{ $percent }% desse elemento

skill-sundering-blow = Golpe Rachador
    .description = Um golpe que encontra as brechas na armadura do inimigo.
    .stats =
        Defesa ignorada { $percent }%
    .effect = +{ $percent }% da Defense ignorada
skill-spellbreaker = Quebra-Encanto
    .description = Um golpe que estilhaça a magia que protege o inimigo.
    .stats =
        Chance de tirar um buff { $percent }%
skill-study-foe = Estudar o Inimigo
    .description = Observa um inimigo de perto e expõe as brechas da guarda dele para todos.
    .stats =
        Dano recebido +{ $percent }%
        De qualquer atacante
        Dura { $seconds } s
    .effect = +{ $percent }% de dano recebido
skill-takedown = Derrubar
    .description = Um golpe com salto que alcança um inimigo no ar e o traz ao chão.
    .stats =
        Alcança inimigos voando
        Encerra o Voo
skill-sweeping-blow = Varredura
    .description = Um golpe largo que acerta todos os inimigos ao alcance.
skill-second-wind = Segundo Fôlego
    .description = Cada inimigo que cai enche o Warrior de fôlego novo.
    .stats =
        Cura ao derrubar { $percent }% do HP máx.
    .effect = { $percent }% do HP máximo ao derrubar
skill-steadfast-cry = Brado Firme
    .description = Um brado que firma a party inteira contra golpes e males.
    .stats =
        Party inteira
        Defesa +{ $percent }%
        Def. Mágica +{ $percent }%
        Chance de status hostil −{ $percent }%
        Dura { $seconds } s
    .effect = +{ $percent }% de Defense e de resistência a status
skill-ethereal-cut = Corte Etéreo
    .description = Um corte que passa pela guarda mais fraca, a armadura ou a proteção contra magia.
    .stats =
        Usa a menor: Defesa ou Def. Mágica

## Archer

skill-precise-shot = Disparo Preciso
    .description = Puxa a corda com calma e solta uma única flecha bem mirada num inimigo.
    .stats =
        Chance de crítico +15%
        Elemento da flecha
skill-bow-mastery = Maestria de Arco
    .description = Anos de arco treinam a mão a puxar mais forte e o olho a achar o alvo.
    .stats =
        Só arcos
        Dano +{ $percent }%
        Precisão +{ $accuracy }
    .effect = +{ $percent }% de dano, +{ $accuracy } de Precisão
skill-double-arrow = Flecha Dupla
    .description = Encaixa duas flechas de uma vez e solta as duas juntas no mesmo inimigo.
    .stats =
        Todas as flechas num só inimigo
skill-arrow-rain = Chuva de Flechas
    .description = Solta um leque de flechas para o alto, que caem entre os inimigos.
    .stats =
        Inimigos ao acaso
        Cada alvo a mais: +1 flecha
skill-piercing-arrow = Flecha Perfurante
    .description = Um tiro tão forte que a flecha atravessa o alvo e acerta o inimigo ao lado.
    .stats =
        Defesa ignorada 30%
        Acerta o vizinho do alvo
skill-eagle-eye = Olho de Águia
    .description = Firma a respiração e estreita o olhar até cada ponto fraco saltar aos olhos.
    .stats =
        Só no Archer
        Chance de crítico +{ $percent }%
        Precisão +{ $accuracy }
        Duração { $seconds } s
        Qualquer arma
    .effect = +{ $percent }% de chance de crítico, +{ $accuracy } de Precisão
skill-celestial-rain = Chuva Celeste
    .description = Esvazia a aljava para o céu; as flechas caem como estrelas sobre os inimigos.
    .stats =
        Elemento da flecha
        Inimigos ao acaso, podem repetir
skill-heavy-bolt = Virote Pesado
    .description = Arma a besta até o limite e dispara um virote pesado.
skill-crossbow-mastery = Maestria de Besta
    .description = A prática com a besta deixa a carga ágil e a mira firme.
    .stats =
        Só bestas
        Dano +{ $percent }%
        Precisão +{ $accuracy }
    .effect = +{ $percent }% de dano, +{ $accuracy } de Precisão
skill-double-bolt = Disparo Duplo
    .description = Carrega dois virotes lado a lado e dispara os dois de uma vez no mesmo inimigo.
    .stats =
        Todos os virotes num só inimigo
skill-quick-reload = Recarga Rápida
    .description = Entra num ritmo em que as mãos recarregam sem pensar.
    .stats =
        Só no Archer
        Velocidade ATB +{ $percent }%
        Duração { $seconds } s
        Qualquer arma
    .effect = barra +{ $percent }% mais rápida
skill-piercing-bolt = Virote Perfurante
    .description = Um virote de ponta endurecida que racha a armadura do inimigo.
    .stats =
        Chance de Break { $percent }%
skill-steady-aim = Mira Firme
    .description = Firma os pés e deixa o mundo parar antes de cada tiro.
    .stats =
        Só no Archer
        Dano +{ $percent }%
        Duração { $seconds } s
        Qualquer arma
    .effect = +{ $percent }% de dano
skill-triple-volley = Rajada Tripla
    .description = Dispara virote atrás de virote no mesmo inimigo sem baixar a besta.
    .stats =
        Todos os virotes num só inimigo
skill-ballista = Balestra
    .description = Dispara o virote mais pesado, que fura armaduras.
    .stats =
        Ignora { $percent }% da Defesa
skill-poison-dart = Dardo Venenoso
    .description = Sopra um dardo embebido em veneno.
    .stats =
        Chance de Veneno { $percent }%
        Veneno { $seconds } s
    .effect = veneno +{ $seconds } s
skill-blowpipe-mastery = Maestria de Zarabatana
    .description = A prática com a zarabatana treina o fôlego a mandar cada dardo certeiro e fundo.
    .stats =
        Só zarabatanas
        Chance de status +{ $percent }%
        Precisão +{ $accuracy }
    .effect = +{ $percent }% de chance de status, +{ $accuracy } de Precisão
skill-sleep-dart = Dardo Sonífero
    .description = Sopra um dardo com uma seiva que dá sono.
    .stats =
        Chance de Sono { $percent }%
        Sono { $seconds } s
    .effect = sono +{ $seconds } s
skill-silence-dart = Dardo Silenciador
    .description = Sopra um dardo cujo veneno adormece a garganta.
    .stats =
        Chance de Silêncio { $percent }%
        Silêncio { $seconds } s
    .effect = silêncio +{ $seconds } s
skill-paralysis-dart = Dardo Paralisante
    .description = Sopra um dardo cujo veneno trava os músculos.
    .stats =
        Chance de Paralisia { $percent }%
        Paralisia { $seconds } s
    .effect = paralisia +{ $seconds } s
skill-exhaust-dart = Dardo Exaustivo
    .description = Sopra um dardo cujo veneno esgota as forças do inimigo.
    .stats =
        Chance de Exaustão { $percent }%
        Exaustão { $seconds } s
    .effect = exaustão +{ $seconds } s
skill-camouflage = Camuflagem
    .description = Se mistura ao ambiente, e os inimigos perdem o Archer de vista.
    .stats =
        Só no Archer
        Chance de ser escolhido { $percent }%
        Duração { $seconds } s
        Qualquer arma
    .effect = escolhido com { $fewer } pontos a menos da chance normal
skill-toxic-cocktail = Coquetel Tóxico
    .description = Sopra um dardo encharcado numa mistura de todos os venenos da bolsa.
    .stats =
        Status tentados { $statuses }
        Chance de cada { $percent }%
        Sorteados entre os da zarabatana
        (veneno, sono, silêncio,
        paralisia, exaustão)
    .effect = +{ $statuses } status
skill-explosive-arrow = Flecha Explosiva
    .description = Solta uma flecha que explode no impacto e pega os inimigos por perto.
    .stats =
        Elemento da flecha
        Cada alvo a mais: +1 vizinho
skill-light-step = Passo Leve
    .description = Anda na ponta dos pés, pronto para escapar de qualquer golpe.
    .stats =
        Só no Archer
        Esquiva +{ $percent }
        Duração { $seconds } s
        Qualquer arma
    .effect = +{ $percent } de Esquiva
skill-serrated-bolt = Virote Serrilhado
    .description = Dispara um virote de ponta farpada que rasga a ferida.
    .stats =
        Chance de Sangramento { $percent }%
        Sangramento { $seconds } s
    .effect = +{ $seconds } s de sangramento
skill-plague-dart = Dardo da Peste
    .description = Sopra um dardo com uma doença que derruba as defesas naturais do inimigo.
    .stats =
        Chance de Doença { $percent }%
        Doença { $seconds } s
        Sorte não resiste mais a status
        Imunidades pegam com { $share }%
    .effect = +{ $percent }% do tempo contra imunidade
skill-patient-hunter = Caçador Paciente
    .description = Treina o caçador a esperar a presa enfraquecer e então golpear mais forte.
    .stats =
        Dano contra status hostil +{ $percent }%
    .effect = +{ $percent }% de dano

skill-homing-arrow = Flecha Rastreadora
    .description = Solta uma flecha que se curva no ar até o alvo.
    .stats =
        Nunca erra
        Ignora Guarda e Barreira
skill-mark-prey = Marcar Presa
    .description = Marca um inimigo para que todo o grupo saiba onde mirar de longe.
    .stats =
        Dano à distância recebido +{ $percent }%
        De qualquer um
        Marca { $seconds } s
        Qualquer arma
    .effect = +{ $percent }% de dano recebido à distância
skill-keen-eye = Olhar Atento
    .description = Treina o olho a achar a brecha na guarda do inimigo.
    .stats =
        Chance de crítico +{ $percent }%
        Qualquer arma
    .effect = +{ $percent }% de chance de crítico
skill-stunning-bolt = Virote Atordoante
    .description = Dispara um virote pesado que tira o fôlego do inimigo.
    .stats =
        Chance de Atordoar { $percent }%
        Atordoamento 3 s
skill-corrosive-dart = Dardo Corrosivo
    .description = Sopra um dardo de ácido que corrói a armadura do inimigo.
    .stats =
        Chance de Break { $percent }%
        Defesa −6% por Break
        Até 5 acúmulos
        Dura a batalha toda

## Paladin

skill-shield-mastery = Maestria de Escudo
    .description = Anos atrás de um escudo ensinam o Paladin a receber nele todo golpe, de aço ou de magia.
    .stats =
        Defesa +{ $percent }%
        Defesa Mágica +{ $percent }%
        Exige escudo
    .effect = +{ $percent }% de Defense e Magic Defense
skill-cover = Cobrir
    .description = O Paladin vigia a party e se joga na frente dos golpes mirados num aliado.
    .stats =
        Proteção { $seconds } s
        Chance de tomar o golpe { $percent }%
    .effect = +{ $seconds } s
skill-heavy-armor = Armadura Pesada
    .description = O corpo se acostuma ao peso da armadura e aguenta muito mais castigo.
    .stats =
        HP máximo +{ $percent }%
    .effect = +{ $percent }% de HP máximo
skill-shield-block = Bloqueio com Escudo
    .description = O Paladin ergue o escudo bem a tempo de desviar parte de um golpe.
    .stats =
        Chance de Bloqueio { $percent }%
        Golpe bloqueado: metade do dano
        Só golpes físicos
        Exige escudo
    .effect = { $percent }% de chance
skill-shield-bash = Golpe de Escudo
    .description = O Paladin acerta o inimigo com o escudo, forte o bastante para deixá-lo zonzo.
    .stats =
        Chance de Atordoar { $percent }%
        Atordoamento { $seconds } s
        Vitalidade soma ao golpe
    .effect = +{ $seconds } s de atordoamento
skill-fortress = Fortaleza
    .description = O Paladin finca os pés no chão e fecha cada brecha da guarda.
    .stats =
        Defesa +{ $percent }%
        Defesa Mágica +{ $percent }%
        Duração { $seconds } s
        Só em si mesmo
    .effect = +{ $percent }% de Defense e Magic Defense
skill-redemption = Redenção
    .description = O Paladin jura carregar as feridas de um aliado, e cada golpe que o aliado recebe cai sobre o Paladin no lugar.
    .stats =
        Duração { $seconds } s
        Dano do aliado vai ao Paladin
        Pelo que a Defesa do aliado deixa passar
        Um aliado, nunca o Paladin
        Não acumula
    .effect = o Paladin recebe { $percent }% a menos
skill-holy-light = Luz Sagrada
    .description = O Paladin faz descer um feixe de luz Sagrada sobre um inimigo.
skill-devotion = Devoção
    .description = A fé afia cada prece e cada golpe feitos em nome da luz.
    .stats =
        Dano Sagrado +{ $percent }%
    .effect = +{ $percent }% de dano Sagrado
skill-sacred-weapon = Arma Sagrada
    .description = O Paladin consagra a arma, e cada golpe que ela acerta arde com luz Sagrada.
    .stats =
        Ataque e golpes: Sagrado
        Dano Sagrado +{ $percent }%
        Duração { $seconds } s
        Só em si mesmo
    .effect = +{ $percent }% de dano Sagrado
skill-holy-blade = Lâmina Sagrada
    .description = O Paladin golpeia com a lâmina envolta em luz Sagrada.
    .stats =
        Magia soma ao golpe
skill-judgment = Julgamento
    .description = O Paladin pronuncia o julgamento Sagrado sobre um inimigo, e a luz desce sobre ele.
    .stats =
        Dano contra fraqueza +30%
skill-consecration = Consagração
    .description = O Paladin consagra o chão sob um inimigo, e a luz Sagrada sufoca a voz dele.
    .stats =
        Chance de Silenciar { $percent }%
        Silêncio { $seconds } s
    .effect = +{ $seconds } s de silêncio
skill-divine-judgment = Juízo Divino
    .description = O Paladin faz cair todo o peso do juízo Sagrado, o golpe mais pesado que a luz conhece.
skill-grace = Graça
    .description = O Paladin reza sobre as próprias feridas, e a luz as fecha a fundo.
    .stats =
        Só em si mesmo
skill-blessed-vigor = Vigor Abençoado
    .description = Um corpo abençoado pela fé aproveita melhor toda cura, venha de quem vier.
    .stats =
        Cura recebida +{ $percent }%
        De qualquer fonte
    .effect = +{ $percent }% de cura recebida
skill-resolve = Determinação
    .description = Uma vontade temperada pela fé resiste ao que tenta envenená-la, prendê-la ou quebrá-la.
    .stats =
        Chance de status hostil −{ $percent }%
    .effect = −{ $percent }% de chance de status hostis
skill-mending = Remendo
    .description = Uma prece simples que fecha as feridas leves de um aliado, para quando não sobrar outra saída.
skill-blessing = Bênção
    .description = A bênção do Paladin fortalece o corpo e o espírito além dos limites naturais.
    .stats =
        Vitalidade +{ $points }
        Espírito +{ $points }
        Pode passar de 255
        Duração { $seconds } s
    .effect = +{ $points } de Vitality e Spirit
skill-reflect-shield = Escudo Refletor
    .description = Um manto de luz ao redor do Paladin devolve parte de cada golpe a quem o desferiu.
    .stats =
        Dano refletido { $percent }%
        Volta como dano Neutro
        Duração { $seconds } s
        Só em si mesmo
    .effect = +{ $percent }% refletido
skill-aegis = Égide
    .description = O último voto do Paladin: quando a morte chega, a luz a segura, a um preço pago em força da mente.
    .stats =
        Dreno de MP −{ $drain } a cada 5 s
        Dura até salvar o Paladin
        Não pode ser desligada
        Só em si mesmo
        Golpe mortal deixa 1 HP
        O resto daquela ação causa 0
        Por vez: MP máximo inicial −{ $percent }%
        Perdido até o fim da batalha
        Terceira vez: sem MP máximo, Morte
    .effect = −{ $drain } MP drenado a cada 5 s
skill-protective-aura = Aura de Proteção
    .description = A presença do Paladin firma a party, e os golpes pesam menos em quem está ao lado dele.
    .stats =
        Dano recebido pelos aliados −{ $percent }%
        Enquanto o Paladin estiver de pé
    .effect = aliados recebem −{ $percent }% de dano
skill-unbreakable-oath = Juramento Inabalável
    .description = O Paladin faz um juramento que nada dobra, e corpo e vontade se mantêm firmes contra tudo.
    .stats =
        Imune a status hostis
        Dano recebido −{ $percent }%
        Duração { $seconds } s
        Só em si mesmo
    .effect = −{ $percent }% de dano recebido
skill-martyrdom = Martírio
    .description = Quanto mais perto de cair, mais a fé firma a guarda do Paladin.
    .stats =
        Defesa +{ $percent }%
        Defesa Mágica +{ $percent }%
        Abaixo de metade do HP
    .effect = +{ $percent }% de Defense e Magic Defense
skill-purifying-strike = Golpe Purificador
    .description = Um golpe Sagrado que queima as bênçãos atrás das quais o inimigo se esconde.
    .stats =
        Chance de tirar um buff { $percent }%
skill-light-lance = Lança de Luz
    .description = O Paladin arremessa uma lança de luz Sagrada que atravessa os inimigos de trás.
    .stats =
        Ignora Guarda e Barreira
        Cada alvo extra: um inimigo atrás
skill-blinding-flash = Clarão Ofuscante
    .description = O Paladin solta um clarão de luz Sagrada que queima os olhos do inimigo.
    .stats =
        Chance de Cegar { $percent }%
        Cegueira { $seconds } s
        Ataques e técnicas erram muito mais
        Magias não são afetadas
    .effect = +{ $seconds } s de cegueira
skill-bane-of-darkness = Flagelo das Trevas
    .description = A fé do Paladin arde mais forte contra as criaturas das trevas.
    .stats =
        Dano em inimigos de Trevas +{ $percent }%
    .effect = +{ $percent }% de dano em inimigos de Trevas

skill-meditation = Meditação
    .description = O Paladin firma a respiração e recolhe de volta as forças da mente.
    .stats =
        MP +{ $amount }
    .effect = +{ $amount } de MP
skill-merciful-blade = Lâmina Piedosa
    .description = Cada ferida que a lâmina do Paladin abre lhe devolve um pouco de vida.
    .stats =
        Dano físico em HP { $percent }%
    .effect = { $percent }% do dano em HP
skill-serene-prayer = Prece Serena
    .description = Uma prece tranquila acalma a mente de toda a party e renova aos poucos suas forças.
    .stats =
        MP máximo por pulso +{ $percent }%
        Pulso a cada 3 s
        Duração { $seconds } s
        Party inteira
    .effect = +{ $percent }% do MP máximo por pulso
skill-purification = Purificação
    .description = O toque do Paladin expulsa o que aflige um aliado e alivia a ferida que fica.
    .stats =
        Cura status hostis
        Exceto Break e Morte
        Cura um pouco
skill-balm = Bálsamo
    .description = Uma luz suave se espalha pela party e alivia as feridas de todos.
    .stats =
        Cura todos os aliados
skill-restoring-light = Luz Restauradora
    .description = Uma luz morna paira sobre a party e fecha as feridas aos poucos.
    .stats =
        Regen { $seconds } s
        HP máximo a cada 3 s +5%
        Party inteira
    .effect = +{ $seconds } s
skill-sacred-veil = Véu Sagrado
    .description = Um véu de luz envolve um aliado e desvia as maldições lançadas contra ele.
    .stats =
        Cargas +{ $charges }
        Cada uma bloqueia um status hostil
        Até 4 cargas
    .effect = +{ $charges } { $charges ->
        [one] carga
       *[other] cargas
    }

## Mage

skill-fire-bolt = Bola de Fogo
    .description = O mago lança um disparo de fogo num inimigo.
    .stats =
        Elemento: Fogo
skill-fire-mastery = Maestria de Fogo
    .description = Treina a mente para moldar fogo e lava com mais força.
    .stats =
        Dano de Fogo e Lava +{ $percent }%
    .effect = +{ $percent }% de dano de Fogo e Lava
skill-fire-burst = Rajada de Fogo
    .description = Explosões de fogo estouram uma atrás da outra num só inimigo.
    .stats =
        Elemento: Fogo
skill-explosion = Explosão
    .description = Uma explosão pesada de fogo que pode pegar os inimigos ao lado do alvo.
    .stats =
        Acerta também um inimigo vizinho
        Elemento: Fogo
        Cada alvo extra: um inimigo vizinho
skill-eruption = Erupção
    .description = A lava irrompe do chão sob um inimigo e pode deixá-lo em chamas.
    .stats =
        Chance de Queimadura { $percent }%
        Queimadura { $seconds } s
        Queimadura a cada 3 s: { $burn }% de (200 + 2× nível + 3× Magic) de Fogo
        A Magic Defense do alvo reduz
        Queimadura baixa a Magic Defense
    .effect = +{ $burn } de queimadura a cada vez
skill-combustion = Combustão
    .description = As chamas do mago grudam e corroem mais fundo o que queimam.
    .stats =
        Dano da Queimadura +{ $percent }%
        Queimadura baixa mais a Magic Def.
    .effect = +{ $percent }% de queimadura
skill-volcano = Vulcão
    .description = O chão se abre e explosões de lava caem por todo o campo de batalha.
    .stats =
        Elemento: Lava
        Cada golpe atinge um inimigo ao acaso
        Chance de Queimadura { $percent }%
        Queimadura { $seconds } s
skill-water-bolt = Jato d'Água
    .description = O mago dispara um jato d'água num inimigo.
    .stats =
        Elemento: Água
skill-water-mastery = Maestria de Água
    .description = Treina a mente para moldar água e gelo com mais força.
    .stats =
        Dano de Água e Gelo +{ $percent }%
    .effect = +{ $percent }% de dano de Água e Gelo
skill-tidal-pulse = Pulso de Maré
    .description = Onda após onda arrebenta sobre um só inimigo.
skill-torrent = Torrente
    .description = Uma torrente d'água atinge um inimigo e pode pesar seus passos, pegando os que estão ao lado.
    .stats =
        Elemento: Água
        Chance de Lentidão { $percent }%
        Lentidão { $seconds } s
        Cada alvo extra: um inimigo vizinho
skill-ice-shard = Estilhaço de Gelo
    .description = Um estilhaço de gelo perfura um inimigo e pode prendê-lo na geada, frágil ao próximo golpe.
    .stats =
        Elemento: Gelo
        Chance de congelar { $percent }%
        Congelado 20 s
        Congelado: a barra para
        Próximo golpe recebido: dano triplo
skill-glacial-heart = Coração Glacial
    .description = Treina a mente para golpear mais forte no instante em que o gelo se parte.
    .stats =
        Golpe que quebra o gelo +{ $percent }%
    .effect = +{ $percent }% num inimigo congelado
skill-blizzard = Nevasca
    .description = Uma tempestade uivante de gelo varre o campo de batalha.
    .stats =
        Elemento: Gelo
        Cada golpe atinge um inimigo ao acaso
        Chance de congelar { $percent }%
skill-wind-bolt = Lâmina de Vento
    .description = O mago corta um inimigo com uma lâmina de vento.
    .stats =
        Elemento: Vento
skill-wind-mastery = Maestria de Vento
    .description = Treina a mente para moldar vento e raio com mais força.
    .stats =
        Dano de Vento e Raio +{ $percent }%
    .effect = +{ $percent }% de dano de Vento e Raio
skill-cyclone = Ciclone
    .description = Rajada após rajada castiga um só inimigo.
skill-gale = Vendaval
    .description = Um vendaval atinge um inimigo e pode pegar os que estão ao lado.
    .stats =
        Barra recomeça em 30%
        Cada alvo extra: um inimigo vizinho
skill-thunderbolt = Relâmpago
    .description = Um raio atinge um inimigo e pode deixá-lo carregado, açoitando os aliados dele a cada golpe que recebe.
    .stats =
        Elemento: Raio
        Chance de eletrificar { $percent }%
        Eletrificado 60 s
        Cada golpe recebido: um raio em outro inimigo ao acaso
        O raio usa a Magic do Mage
skill-conductivity = Condutividade
    .description = Treina a mente para conduzir mais força pelos raios que um inimigo carregado solta.
    .stats =
        Raios da eletrificação +{ $percent }%
    .effect = +{ $percent }% nos raios da eletrificação
skill-thunderstorm = Tempestade de Raios
    .description = Uma tempestade desaba e raios caem por todo o campo de batalha.
    .stats =
        Elemento: Raio
        Cada golpe atinge um inimigo ao acaso
        Chance de eletrificar { $percent }%
skill-stone-bolt = Pedrada
    .description = O mago arremessa num inimigo uma pedra arrancada da terra.
    .stats =
        Elemento: Terra
skill-earth-mastery = Maestria de Terra
    .description = Treina a mente para moldar terra e sombra com mais força.
    .stats =
        Dano de Terra e Sombra +{ $percent }%
    .effect = +{ $percent }% de dano de Terra e Sombra
skill-stone-spikes = Espinhos de Pedra
    .description = Espinhos de pedra brotam do chão sob um só inimigo.
    .stats =
        Elemento: Terra
skill-quake = Tremor
    .description = O chão treme sob um inimigo e pode rachar sua guarda, chegando aos que estão ao lado.
    .stats =
        Chance de Break { $percent }%
        Cada alvo extra: um inimigo vizinho
skill-shadow-grasp = Garra das Sombras
    .description = Mãos de sombra agarram um inimigo e podem prendê-lo aos outros que seguram, e a ferida de um é sentida por todos.
    .stats =
        Elemento: Sombra
        Chance de Elo Sombrio { $percent }%
        Elo Sombrio 60 s
        Dano dividido entre presos { $share }%
        −10% a cada golpe seguinte da mesma ação
    .effect = +{ $share }% do dano compartilhado
skill-deep-bond = Vínculo Profundo
    .description = Treina a mente para golpear mais forte os inimigos presos pela sombra.
    .stats =
        Dano em quem tem Elo Sombrio +{ $percent }%
    .effect = +{ $percent }% nos inimigos presos
skill-abyss = Abismo
    .description = Ondas de sombra sobem do fundo e rolam por todo o campo de batalha.
    .stats =
        Elemento: Sombra
        Cada golpe atinge um inimigo ao acaso
        Chance de Elo Sombrio { $percent }%
skill-vast-mind = Mente Vasta
    .description = O estudo alarga a mente, que passa a guardar mais energia mágica.
    .stats =
        MP máximo +{ $percent }%
    .effect = +{ $percent }% de MP máximo
skill-mana-drain = Dreno de Mana
    .description = O mago arranca a energia mágica de um inimigo e a toma para si.
    .stats =
        MP tomado { $amount }
        Metade de um chefe
        Um chefe drenado resiste a outro dreno por um tempo
    .effect = +{ $amount } de MP drenado
skill-arcane-barrier = Barreira Arcana
    .description = O mago ergue ao redor de si uma casca de força arcana, alimentada pela própria energia.
    .stats =
        Só no próprio mago
        Dano recebido −{ $percent }%
        Duração { $seconds } s
        MP drenado { $drain } a cada 5 s
    .effect = −{ $drain } MP drenado a cada 5 s
skill-mana-transfer = Transferir Mana
    .description = O mago derrama a própria energia mágica num aliado.
    .stats =
        MP dado { $amount }
    .effect = +{ $amount } de MP dado
skill-arcane-focus = Foco Arcano
    .description = O mago concentra a mente inteira na magia que vai lançar.
    .stats =
        Só no próprio mago
        Dano mágico +{ $percent }%
        Duração { $seconds } s
    .effect = +{ $percent }% de dano mágico
skill-mind-elevation = Elevar a Mente
    .description = O mago eleva a mente de um aliado e aguça a magia dele.
    .stats =
        Magic +{ $points }
        Duração { $seconds } s
    .effect = +{ $points } de Magic
skill-resonance = Ressonância
    .description = Treina a mente para deixar cada magia ressoar e se lançar outra vez.
    .stats =
        Chance de eco +{ $percent }%
    .effect = +{ $percent }% de chance de eco
skill-meteor-shower = Chuva de Meteoros
    .description = O mago chama pedras do céu para castigar o campo de batalha.
    .stats =
        Elemento: Neutro
        Cada golpe atinge um inimigo ao acaso
        Chance de Atordoamento { $percent }%
        Atordoamento { $seconds } s
skill-ember-aura = Aura Ígnea
    .description = O mago se envolve em brasas, defendendo e atacando com ele, e suas magias de Fogo e Lava ficam mais ferozes.
    .stats =
        Só no próprio mago
        Duração { $seconds } s
        Defende e ataca com Fogo
        Magias de Fogo e Lava +{ $percent }%
        Uma aura por vez
    .effect = +{ $percent }% de dano
skill-tide-aura = Aura das Marés
    .description = O mago se envolve em maré, defendendo e atacando com ele, e suas magias de Água e Gelo ficam mais ferozes.
    .stats =
        Só no próprio mago
        Duração { $seconds } s
        Defende e ataca com Água
        Magias de Água e Gelo +{ $percent }%
        Uma aura por vez
    .effect = +{ $percent }% de dano
skill-gale-aura = Aura dos Ventos
    .description = O mago se envolve em vento, defendendo e atacando com ele, e suas magias de Vento e Raio ficam mais ferozes.
    .stats =
        Só no próprio mago
        Duração { $seconds } s
        Defende e ataca com Vento
        Magias de Vento e Raio +{ $percent }%
        Uma aura por vez
    .effect = +{ $percent }% de dano
skill-stone-aura = Aura Telúrica
    .description = O mago se envolve em pedra, defendendo e atacando com ele, e suas magias de Terra e Sombra ficam mais ferozes.
    .stats =
        Só no próprio mago
        Duração { $seconds } s
        Defende e ataca com Terra
        Magias de Terra e Sombra +{ $percent }%
        Uma aura por vez
    .effect = +{ $percent }% de dano
skill-ignite = Incendiar
    .description = Uma explosão de fogo que faz as chamas de um inimigo queimando arderem todas de uma vez.
    .stats =
        Elemento: Fogo
        Acaba com a Queimadura do alvo
        Soma { $percent }% da Queimadura restante
        Sem Queimadura: metade do dano
    .effect = +{ $percent }% da Queimadura restante
skill-healing-mist = Névoa Curativa
    .description = Uma névoa suave envolve um aliado, fechando feridas e o aliviando por um tempo.
    .stats =
        Cura um pouco
        Regen 30 s
skill-updraft = Corrente Ascendente
    .description = Uma corrente de vento ergue um aliado e acelera seus próximos turnos.
    .stats =
        Cargas de Ímpeto { $charges }
        Cada: um turno de ATB a 2× velocidade
        Conta da próxima barra vazia (a do próprio mago, na hora)
        Até 4 cargas
    .effect = +{ $charges } { $charges ->
        [one] carga
       *[other] cargas
    }
skill-stoneskin = Pele de Pedra
    .description = O mago endurece a pele de um aliado como pedra contra os golpes.
    .stats =
        Barreira { $seconds } s
        Dano físico recebido −50%
    .effect = +{ $seconds } s
skill-channeling = Canalizar
    .description = Treina a mente para tirar a mesma magia de menos energia mágica.
    .stats =
        Chance de metade do MP { $percent }%
    .effect = { $percent }% de chance de metade do MP
