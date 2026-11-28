# Textos da interface (menus, configurações, status). O conteúdo do jogo fica em arquivos próprios.

ui-game-title = RPG

ui-server-status = { $status ->
    [ok] Servidor online
    [checking] Verificando o servidor…
   *[unavailable] Servidor indisponível
}

ui-language = Idioma
ui-language-en-US = English
ui-language-pt-BR = Português

## Sandbox

ui-sandbox-title = Sandbox
ui-sandbox-scenarios = Cenários do sandbox

## Batalha

ui-battle-connecting = Conectando…
ui-battle-disconnected = Conexão perdida. Recarregue a página.
ui-command-attack = Atacar
ui-command-magic = Magia
    .description = Feitiços que gastam MP. Silêncio os bloqueia.
ui-command-technic = Técnica
    .description = Técnicas da classe, que gastam MP. Exausto as bloqueia.
ui-command-item = Item
    .description = Usa um item da mochila.
ui-command-back = Voltar
ui-command-choose-target = Escolha um alvo
ui-command-waiting = Todos os heróis têm uma ação. C cancela uma delas.
ui-command-description = Descrição
ui-command-withdraw = Cancelar { $action }? C confirma · Tab troca o herói · Esc volta
ui-battle-keys = ←→↑↓ escolher · Enter/Z confirmar (segurar: repetir a última) · Esc/X voltar · Tab trocar herói · C cancelar uma ação · M memória · T Ativo/Espera
ui-battle-sound = Som: { $state ->
    [on] ligado
   *[off] desligado
}
ui-battle-memory = Memória de ação: { $state ->
    [on] ligada
   *[off] desligada
}
ui-stat-hp = HP
ui-stat-mp = MP
ui-mp-cost = { $cost } MP
ui-mp-cost-per-target = { $cost } MP × alvo
ui-preview-damage = { $min }~{ $max }
ui-preview-damage-exact = { $amount }
ui-preview-hit = { $range } · { $percent }% acerto
ui-preview-heal = +{ $amount } HP
ui-preview-mp = +{ $amount } MP
ui-preview-revive = Volta com { $hp } HP
ui-preview-status = { $status } { $percent }%
ui-item-count = ×{ $count }
ui-popup-miss = Miss
ui-popup-resist = Resist
ui-popup-immune = Immune
ui-popup-stolen = Furtado: { $item }
ui-popup-paralyzed = Paralisado!
ui-popup-echo = Eco!
ui-popup-recovered = Recuperado: { $item }
ui-outcome-victory = Vitória!
ui-outcome-defeat = Derrota…
ui-outcome-escaped = Vocês fugiram!
ui-outcome-restart = Lutar de novo

## Status

ui-status-poison = Veneno
ui-status-regen = Regen
ui-status-sleep = Sono
ui-status-silence = Silêncio
ui-status-exhaust = Exausto
ui-status-haste = Aceleração
ui-status-slow = Lentidão
ui-status-paralyze = Paralisia
ui-status-flight = Voo
ui-status-focus = Foco
ui-status-barrier = Barreira
ui-status-magic_barrier = Barreira Mágica
ui-status-distracted = Distraído
ui-status-cover = Proteção
ui-status-guard = Guarda
ui-status-analyzed = Analisado

## Comandos recusados e erros

ui-reject-no-battle = Não há batalha em andamento.
ui-reject-not-player-controlled = Esse personagem não é seu.
ui-reject-cannot-command = Esse herói já tem uma ação (C cancela) ou está agindo.
ui-reject-nothing-to-withdraw = Não há ação para cancelar.
ui-reject-unknown-action = Esse personagem não conhece essa ação.
ui-reject-no-escape = Não há chance de fugir.
ui-reject-no-line = Não há nada para ler.
ui-reject-silenced = Silenciado: sem magia.
ui-reject-exhausted = Exausto: sem técnicas.
ui-reject-not-enough-mp = MP insuficiente.
ui-reject-out-of-item = Não sobrou nenhum.
ui-reject-invalid-target = Alvo inválido.
ui-error-bad-message = O servidor não entendeu o pedido.
ui-error-sandbox-disabled = O sandbox não está disponível neste servidor.
ui-error-unknown-scenario = Cenário não encontrado.
ui-error-invalid-speed = Velocidade não permitida.

## Painel de debug

ui-debug-title = Debug
ui-debug-tick = Tick { $tick }
ui-debug-seed = Seed
ui-debug-pause = Pausar
ui-debug-resume = Continuar
ui-debug-step = Avançar
ui-debug-speed = Velocidade
ui-debug-time-mode = Tempo
ui-time-active = Ativo
ui-time-wait = Espera
ui-debug-auto = Batalha automática
ui-debug-restart = Reiniciar
ui-debug-fill = ATB
ui-debug-knock-out = KO
ui-debug-apply-status = Status
ui-debug-status = Status a aplicar
ui-debug-log = Log de eventos

## Log de eventos

ui-log-action = { $actor } usa { $action } em { $targets }
ui-log-damage = { $target } sofre { $amount }{ $tags }
ui-log-tag-critical = crítico
ui-log-tag-distracted = distraído
ui-log-tag-guarded = defendeu
ui-log-tag-weak = fraqueza
ui-log-tag-resist = resistiu
ui-log-tag-immune = imune
ui-log-heal = { $target } recupera { $amount } de HP
ui-log-mp = { $target } recupera { $amount } de MP
ui-log-revive = { $target } revive com { $hp } de HP
ui-log-poison = { $target } perde { $amount } de HP pelo veneno
ui-log-regen = { $target } regenera { $amount } de HP
ui-log-miss = Miss em { $target }
ui-log-cover = { $protector } protege { $target }
ui-log-escape-offered = A party pode fugir por { $seconds } s
ui-log-escape-closed = A chance de fugir passou
ui-log-line = { $actor }: “{ $line }”
ui-log-summon = { $actor } chama { $target } para a batalha
ui-log-stole = { $actor } furta { $item } de { $target }
ui-log-echoed = A magia de { $actor } ecoa em { $targets }
ui-log-fled = { $actor } foge com o que furtou
ui-log-recovered = { $actor } larga { $item }
ui-log-status-gain = { $target } recebe { $status }
ui-log-status-lose = { $target } perde { $status }
ui-log-resist = { $target } resiste a { $status }
ui-log-immune = { $target } é imune a { $status }
ui-log-knocked-out = { $target } foi nocauteado
ui-log-failed = { $actor } falha em { $action }
ui-log-cancelled = { $actor } cancela { $action }

## Conta

ui-account-sign-up = Criar conta
ui-account-log-in = Entrar
ui-account-log-out = Sair
ui-account-recover = Trocar a senha com a recovery key
ui-account-forgot = Esqueceu a senha?
ui-account-have-account = Já tem conta? Entrar
ui-account-logged-in = Conectado como { $username }
ui-account-username = Usuário
ui-account-username-rule = 8 a 20 letras e números, sem espaços nem símbolos.
ui-account-password-current = Senha
ui-account-password-new = Nova senha
ui-account-password-confirm = Repita a senha
ui-account-password-rule = 8 a 64 caracteres.
ui-account-recovery-key = Recovery key
ui-account-error-mismatch = As duas senhas são diferentes.
ui-account-error-invalid_username = O usuário precisa de 8 a 20 letras e números, nada mais.
ui-account-error-invalid_password = A senha precisa de 8 a 64 caracteres.
ui-account-error-username_taken = Esse usuário já existe.
ui-account-error-wrong_credentials = Usuário ou senha incorretos.
ui-account-error-wrong_recovery_key = Usuário ou recovery key incorretos.
ui-account-error-too_many_attempts = Tentativas demais. Espere 15 minutos e tente de novo.
ui-account-error-not_logged_in = Você não está conectado.
ui-account-error-unavailable = O servidor está indisponível. Tente mais tarde.
ui-recovery-key-title = Sua recovery key
ui-recovery-key-explain = Essa chave é o único jeito de trocar a senha se você esquecê-la. Ela só aparece agora.
ui-recovery-key-copy = Copiar
ui-recovery-key-copied = Copiada
ui-recovery-key-warning = Guarde em lugar seguro (um gerenciador de senhas, um papel). Sem ela, esquecer a senha significa perder a conta. Nunca a compartilhe.
ui-recovery-key-saved = Guardei minha recovery key
ui-recovery-key-continue = Continuar
ui-error-not-logged-in = Entre na sua conta para jogar.
ui-error-mode-locked = A história ainda não liberou este modo.
ui-error-no-game = Nenhum jogo aberto.
ui-error-unavailable = O servidor não conseguiu carregar ou salvar o jogo. Tente mais tarde.
ui-error-opened-elsewhere = O jogo foi aberto em outra aba ou aparelho. Recarregue para jogar aqui.
ui-error-too-many-messages = Mensagens demais: vá com calma.

## Jogo

ui-play = Jogar
ui-mode-campaign = Campanha
ui-mode-multiplayer = Multiplayer
ui-mode-new = Novo jogo
ui-mode-continue = Continuar
ui-mode-locked = Bloqueado
ui-mode-locked-hint = O Multiplayer é liberado mais adiante na história da Campanha.
ui-kalds = { $amount } { $amount ->
        [one] Kald
       *[other] Kalds
    }
ui-continue = Continuar
ui-close = Fechar
ui-world-map = Mapa-múndi
ui-time-mode = Tempo de batalha
ui-map-keys = Setas andam · Tab escolhe o destino · Enter/Z usa · L observa · B missões · A embosca · Esc party · M mapa-múndi
ui-opening-enemy_ambush = Emboscada! Os monstros atacam de surpresa.
ui-opening-party_ambush = Ataque surpresa!
ui-move = Mover
ui-move-keys = Setas escolhem · Enter/Z vai · Esc/X ou Tab volta
ui-move-path = Caminho
ui-move-target = { $arrow } { $name }
ui-node-exit = Ir para { $place }
ui-node-battle = Lutar
ui-node-boss = Enfrentar o chefe
ui-node-ambush = Emboscar
ui-node-chest = Abrir o baú
ui-node-npc = Falar com { $name }
ui-node-shop = Comprar
ui-node-temple = Descansar e salvar aqui
ui-shop-title = Loja
ui-shop-buy = Comprar
ui-shop-sell = Vender
ui-shop-nothing = Nada para vender.
ui-shop-line = { $price } · tem { $owned }
ui-shop-keys = ↑↓ escolhe · Enter/Z compra ou vende um · ←/→ comprar ou vender · Esc sai
ui-shop-leave = Sair
ui-victory-title = Vitória!
ui-victory-xp = { $xp } de experiência
ui-victory-kalds = { $amount } { $amount ->
        [one] Kald
       *[other] Kalds
    }
ui-found-item = { $name } ×{ $count }
ui-level-up = { $name } chegou ao nível { $level }!
ui-learned = Aprendeu { $action }
ui-defeat-title = Derrota…
ui-defeat-text = A party acorda no último templo, curada.
ui-rested-title = Descanso
ui-notice-title = Ainda não
ui-rested-text = A party está curada. Se cair, volta para cá.
ui-found-title = Encontrado
ui-party-title = Party
ui-party-level = Nível { $level }
ui-party-xp = { $xp } / { $next } de experiência
ui-party-weapon = Arma
ui-party-armor = Armadura
ui-party-accessory = Acessório
ui-party-none = (nenhuma)
ui-party-no-actions = Nenhuma técnica ou magia ainda
ui-party-use = { $item } ({ $count })
ui-party-tools = Ferramentas: { $names }
ui-party-quest-items = Itens de missão: { $names }
ui-stat-attack = Ataque
ui-stat-defense = Defesa
ui-stat-magic-attack = Magia
ui-stat-magic-defense = Def. Mágica
ui-stat-agility = Agilidade
ui-stat-luck = Sorte
ui-game-error-busy = Agora não.
ui-game-error-no_such_node = Não dá para ir até lá.
ui-game-error-no_trail = Não há caminho para lá.
ui-game-error-barrier = A Campanha ainda não abriu este caminho.
ui-game-error-nothing_here = Nada para fazer aqui.
ui-game-error-no_monsters = Nenhum monstro anda por aqui.
ui-game-error-no_such_choice = Essa resposta não existe.
ui-game-error-not_for_sale = A loja não negocia isso.
ui-game-error-not_enough_kalds = Kalds insuficientes.
ui-game-error-not_owned = Você não tem isso.
ui-game-error-cannot_equip = Esse herói não pode usar isso.
ui-game-error-not_usable_here = Isso não faz nada agora.
ui-game-error-no_such_hero = Herói inexistente.
ui-game-error-bag_full = Não cabe mais disso.

# Missions, ranks, Game Over
ui-node-inn = Descansar ({ $price } { $price ->
        [one] Kald
       *[other] Kalds
    })
ui-node-board = Ver as missões
ui-node-gather = Colher ({ $quest })
ui-node-look = Observar
ui-node-sealed = Fechado por enquanto.
ui-board-title = Quadro de missões
ui-board-empty = Nenhuma missão no quadro.
ui-board-accept = Aceitar
ui-board-locked = Rank insuficiente
ui-board-taken = Em andamento
ui-board-done = Concluída
ui-quest-done = Missão concluída: { $name }
ui-game-over-title = Game Over
ui-game-over-text = A party caiu. Continuar volta ao último ponto salvo.
ui-game-error-not_on_board = Essa missão não está neste quadro.
ui-game-error-rank_too_low = Seu rank na Guilda é baixo demais para isso.
ui-game-error-quest_taken = Você já pegou essa missão.
ui-game-error-sealed = Fechado por enquanto.
ui-rank-bronze = Bronze
ui-rank-silver = Prata
ui-rank-gold = Ouro
ui-rank-platinum = Platina
ui-rank-diamond = Diamante
ui-rank-orichalcum = Oricalco
ui-rank-dracite = Draconita

## Montar batalha (sandbox)

ui-setup-title = Montar batalha
ui-setup-party = Heróis ({ $count }/{ $max })
ui-setup-level = Level
ui-setup-guest = Convidado (luta sozinho)
ui-setup-enemies = Monstros ({ $count }/{ $max })
ui-setup-monster = Monstro
ui-setup-monster-level = { $name } (Lv { $level })
ui-setup-add = Adicionar
ui-setup-remove = Tirar
ui-setup-bag = Mochila
ui-setup-opening = Início
ui-setup-opening-normal = Normal
ui-setup-opening-party_ambush = Heróis emboscam
ui-setup-opening-enemy_ambush = Monstros emboscam
ui-setup-start = Começar a batalha
ui-setup-again = Mudar participantes

## Wiki (sandbox)

ui-wiki-title = Wiki do jogo
ui-wiki-loading = Carregando a wiki…
ui-wiki-unavailable = A wiki completa só existe nas builds com sandbox.
ui-wiki-search = Buscar monstros, itens, habilidades…
ui-wiki-boss = Chefe
ui-wiki-stat-strength = Força
ui-wiki-stat-dexterity = Destreza
ui-wiki-stat-agility = Agilidade
ui-wiki-col-secondary = Atributo secundário
ui-wiki-secondary = { $attribute }: +1% de { $boosts } a cada 5 pontos
ui-wiki-boosts-damage = dano
ui-wiki-boosts-healing = cura
ui-wiki-boosts-chance = chance
ui-wiki-boosts-duration = duração
ui-wiki-stat-vitality = Vitalidade
ui-wiki-stat-magic = Magia
ui-wiki-stat-spirit = Espírito
ui-wiki-stat-luck = Sorte
ui-wiki-stat-weaponAttack = Arma
ui-wiki-stat-armorDefense = Armadura
ui-wiki-stat-armorMagicDefense = Armadura mágica
ui-wiki-stat-attack = Ataque
ui-wiki-stat-defense = Defesa
ui-wiki-stat-magicDefense = Def. mágica
ui-wiki-stat-accuracy = Precisão %
ui-wiki-stat-criticalChance = Crítico %
ui-wiki-stat-evasion = Esquiva %
ui-wiki-nowhere = nenhum lugar ainda
ui-wiki-carries = Carrega { $item } ×{ $count }
ui-wiki-melee = Corpo a corpo
ui-wiki-category-attack = Ataque
ui-wiki-category-magic = Magia
ui-wiki-category-technic = Técnica
ui-wiki-category-item = Item
ui-wiki-target-single_enemy = Um inimigo
ui-wiki-target-all_enemies = Todos os inimigos
ui-wiki-target-random_enemies = Inimigos aleatórios
ui-wiki-target-single_ally = Um aliado
ui-wiki-target-all_allies = Todos os aliados
ui-wiki-target-user = Si mesmo
ui-wiki-known-by = Usada por:
ui-wiki-slot-weapon = Arma
ui-wiki-slot-armor = Armadura
ui-wiki-slot-accessory = Acessório
ui-wiki-title-whole = Wiki completa (sandbox)
ui-wiki-login = Entre na sua conta para ver a sua wiki.
ui-wiki-discovered-only = Aqui aparece só o que você já descobriu: monstros depois da primeira luta, itens e equipamentos que teve ou viu numa loja, e as ações da sua party.
ui-wiki-status-about-poison = Perde 5% do HP máximo a cada 3 s.
ui-wiki-status-about-regen = Recupera 5% do HP máximo a cada 3 s.
ui-wiki-status-about-sleep = A barra de ATB para até levar dano ou o status acabar.
ui-wiki-status-about-silence = Não pode usar magias.
ui-wiki-status-about-exhaust = Não pode usar técnicas.
ui-wiki-status-about-haste = A barra de ATB enche duas vezes mais rápido. Substitui a Lentidão.
ui-wiki-status-about-slow = A barra de ATB enche na metade da velocidade. Substitui a Aceleração.
ui-wiki-status-about-barrier = O dano físico recebido cai pela metade.
ui-wiki-status-about-magic_barrier = O dano mágico recebido cai pela metade.
ui-wiki-status-about-distracted = O próximo golpe recebido causa 150% do dano e não pode ser esquivado. Acaba nesse golpe ou quando a própria barra de ATB enche.
ui-wiki-status-about-cover = Protege os aliados: um ataque de alvo único contra um deles tem 70% de chance de acertar quem protege.
ui-wiki-status-about-guard = Em guarda: cada golpe físico tem chance (15%, mais com Sorte) de causar só metade do dano.
ui-wiki-status-about-paralyze = A barra de ATB esvazia ao pegar e enche 25% mais devagar; cada ação tem 70% de chance de falhar, 0,2% a menos por ponto de Vitalidade.
ui-wiki-status-about-focus = O dano mágico causado fica 30% maior.
ui-wiki-status-about-flight = No ar: ações corpo a corpo não o alcançam.
ui-wiki-status-about-analyzed = Atributos, fraquezas, resistências e imunidades ficam conhecidos pelo outro lado até o fim da batalha.
ui-element-fire = Fogo
ui-element-water = Água
ui-element-wind = Vento
ui-element-earth = Terra
ui-element-lava = Lava
ui-element-ice = Gelo
ui-element-lightning = Raio
ui-element-shadow = Sombra
ui-element-holy = Sagrado
ui-element-dark = Trevas
ui-element-ghost = Fantasma
ui-element-life = Vida
ui-element-gravity = Gravidade
ui-element-plasma = Plasma
ui-element-death = Morte
ui-element-neutral = Neutro
ui-wiki-attunement = { $element } { $level }
ui-wiki-beats = vence { $element }
ui-wiki-pair = forte contra { $element }, e vice-versa
ui-wiki-undermined-by = fraqueza menor: { $element }
ui-wiki-undermines = fere { $element } mais forte (fraqueza menor)
ui-wiki-defense-level = Nível do alvo:
ui-wiki-element-rule-bonuses = Os bônus de equipamento e de buff se somam entre si e multiplicam o valor desta tabela.
ui-wiki-element-rule-undermines = Fraqueza menor (Sagrado → Morte, Sombra → Vida, Gelo → Plasma, Raio → Gravidade): 150 / 150 / 125 / 125%, para todo inimigo de tier 3 ter um counter.
ui-wiki-element-about-ghost = vence o próprio Fantasma (em vez de ser absorvido), e nenhum ataque Neutro o fere
ui-wiki-element-about-life = cada golpe devolve a quem bate 100% do dano causado por nível do elemento de quem bate (até 400%), acima do limite de 9999
ui-wiki-element-about-gravity = cada golpe tira Destreza até o fim da batalha (um ponto a cada 120/100/80/60 de dano, pelo nível de quem bate); sem nenhuma, o alvo fica Sem Tempo
ui-wiki-element-about-plasma = cada golpe tenta de 1 a 4 status (pelo nível de quem bate) entre Veneno, Lentidão, Silêncio e Sono; a Sorte dos dois conta
ui-wiki-element-about-death = cada golpe tira MP e MP máximo até o fim da batalha (um ponto a cada 60/50/40/30 de dano, pelo nível de quem bate); MP máximo 0 é Morte
ui-wiki-element-rules = Regras
ui-wiki-element-rule-levels = Nível: o elemento de cada combatente vai de 1 a 4; golpes não têm nível. Quanto maior o nível do alvo, mais denso o seu elemento: sofre menos do que o vence e resiste mais a tiers abaixo. As relações andam em degraus de 25% e os tiers em degraus de 10%, então qualquer relação pesa mais que qualquer tier; nada passa de 200%.
ui-wiki-element-rule-relations = Vencer o elemento do alvo: 200 / 200 / 175 / 150% (alvo de nível 1 a 4). Um par: 200 / 175 / 150 / 150%. Se o elemento do alvo vence o do golpe, o alvo é imune, qualquer que seja o nível.
ui-wiki-element-rule-tiers = Um tier acima do alvo: 120 / 120 / 110 / 110%; dois: 140 / 130 / 120 / 120%. Um tier abaixo: 90 / 80 / 70 / 60%; dois: 80 / 70 / 60 / 50%.
ui-wiki-element-rule-same = O mesmo elemento é absorvido: o alvo recupera 25 / 50 / 75 / 100% do dano. Exceção: Fantasma contra Fantasma, que o vence.
ui-wiki-element-rule-neutral = Neutro (sem elemento) não se defende de nenhum elemento: todo golpe com elemento entra inteiro; um golpe sem elemento causa 100 / 75 / 50 / 50% nele (Neutro 1 a 4). Um golpe sem elemento bate como tier 1 sem relação, e não fere um Fantasma.
ui-popup-weak = Weak
ui-popup-status-resisted = Resist { $status }
ui-popup-status-immune = Immune { $status }
ui-status-timeless = Sem Tempo
ui-status-death = Morte
ui-wiki-status-about-timeless = Sem Destreza (Gravidade): a barra de ATB congela e a ação já escolhida fica parada no ar. Ainda pode levar dano e ser curado. Dura a batalha inteira, mesmo depois de cair; a party toda Sem Tempo perde a luta.
ui-wiki-status-about-death = MP máximo zerado (Morte): o espírito se esgotou. Cai e não pode ser revivido nesta batalha.
ui-log-agility-lost = { $target } perde { $amount } de Agilidade
ui-log-max-mp-lost = { $target } perde { $amount } de MP máximo
ui-wiki-col-name = Nome
ui-wiki-col-level = Nível
ui-wiki-col-rank = Rank
ui-wiki-col-xp = XP
ui-wiki-col-element = Elemento
ui-wiki-col-kalds = Kalds
ui-wiki-not-found = Esse monstro não está na wiki (ainda).
ui-wiki-section-damage = Dano recebido por elemento
ui-wiki-damage-note = Dano de um golpe de cada elemento contra este monstro, no nível do elemento dele; 100% é o dano normal. Verde: mais dano; vermelho: menos.
ui-wiki-damage-immune = Imune
ui-wiki-damage-absorbs = Absorve { $percent }%
ui-wiki-section-immunities = Imunidades
ui-wiki-shrugs-off = Não sente { $category }
ui-wiki-section-abilities = Habilidades
ui-wiki-section-behavior = Comportamento
ui-wiki-no-script = Ataca quem estiver na frente.
ui-wiki-section-where = Onde aparece
ui-wiki-section-loot = Loot
ui-wiki-no-loot = Não deixa itens.
ui-wiki-loot-item = Item
ui-wiki-loot-chance = Chance
ui-wiki-loot-count = Quantidade
ui-wiki-loot-band = Frequência
ui-wiki-band-common = Comum
ui-wiki-band-uncommon = Incomum
ui-wiki-band-semi_rare = Semi-raro
ui-wiki-band-rare = Raro
ui-wiki-band-very_rare = Muito raro
ui-rarity-common = Common
ui-rarity-rare = Rare
ui-rarity-epic = Epic
ui-rarity-legendary = Legendary
ui-rarity-unique = Unique
ui-wiki-any-element = Qualquer elemento
ui-wiki-chart = Tabela completa
ui-wiki-chart-corner = Ataque ↓ / Alvo →
ui-wiki-chart-note = Dano de um golpe de cada elemento (linhas) contra um alvo de cada elemento (colunas) no nível escolhido; 100% é o dano normal. Verde: mais dano; vermelho: menos.
ui-wiki-col-action = Ação
ui-wiki-col-category = Categoria
ui-wiki-col-classes = Classes
ui-wiki-col-data = Dados
ui-wiki-col-duration = Duração
ui-wiki-col-effect = Efeito
ui-wiki-col-monster = Monstro
ui-wiki-col-rarity = Raridade
ui-wiki-col-relations = Relações
ui-wiki-col-slot = Tipo
ui-wiki-col-status = Status
ui-wiki-col-target = Alvo
ui-wiki-col-tier = Tier
ui-wiki-database = Banco de dados
ui-wiki-dropped-by = Dropado por
ui-wiki-dropped-by-none = Nenhum monstro deixa este item.
ui-wiki-filter = Filtrar esta lista
ui-wiki-none = Nada encontrado.
ui-wiki-results = Resultados para “{ $query }”
ui-wiki-rules = Regras de batalha
ui-wiki-search-go = Buscar
ui-wiki-section-actions = Habilidades
ui-wiki-section-elements = Elementos
ui-wiki-section-equipment = Equipamentos
ui-wiki-section-items = Itens
ui-wiki-section-monsters = Monstros
ui-wiki-sections = Seções da wiki
ui-wiki-section-statuses = Status
ui-wiki-used-by-items = Usada pelos itens
ui-wiki-xp-per-hp = XP/HP
ui-wiki-yes = Sim
ui-wiki-no = Não
ui-wiki-behavior-note = Em cada fase, o monstro usa a primeira regra (de cima para baixo) cuja condição vale; se nenhuma vale, sorteia entre as de “Senão”, pela chance.
ui-wiki-phase-start = Do início da luta
ui-wiki-phase-from = Com { $percent }% do HP ou menos
ui-wiki-col-when = Quando
ui-wiki-col-does = Usa
ui-wiki-when-otherwise = Senão, sorteia
ui-wiki-when-and = e
ui-wiki-when-user_hp_below = Com menos de { $percent }% do HP
ui-wiki-when-ally_hp_below = Um aliado com menos de { $percent }% do HP
ui-wiki-when-ally_knocked_out = Um aliado caído
ui-wiki-when-opponent_has_status = Um oponente com { $status }
ui-wiki-when-user_lacks_status = Sem { $status }
ui-wiki-when-ally_named_fell = Quando { $name } cai
ui-wiki-when-allies_named_all_down = Todos os { $name } caídos
ui-wiki-when-every_n_actions = A cada { $actions } ações
ui-wiki-when-every_few_actions = A cada { $min }–{ $max } ações
ui-wiki-when-alone = Sozinho em campo
ui-wiki-when-holds_loot = Segurando um item roubado
ui-wiki-when-used_once = Uma vez por luta
ui-wiki-when-used_fewer_than = Até { $times } vezes por luta
ui-wiki-when-user_has_status = Com { $status }
ui-wiki-when-lacks_status_for = Sem { $status } há { $actions } ações
ui-wiki-pick-random_opponent = Oponente aleatório
ui-wiki-pick-lowest_hp_opponent = Oponente mais ferido
ui-wiki-pick-opponent_with_status = Oponente com { $status }
ui-wiki-pick-user = Si mesmo
ui-wiki-pick-random_ally = Aliado aleatório
ui-wiki-pick-lowest_hp_ally = Aliado mais ferido
ui-wiki-pick-knocked_out_ally = Aliado caído
ui-wiki-pick-ally_named = { $name }
ui-wiki-pick-knocked_out_ally_named = { $name } caído
ui-wiki-link = Wiki do jogo
ui-escape-run = Fugir (F)
ui-escape-stay = Continuar lutando
ui-escape-seconds = { $seconds } s restantes
ui-gathered = +{ $count } colhidas para { $quest }

## Wiki: classes e Mastery Trees

ui-wiki-section-classes = Classes
ui-wiki-class-tree = Mastery Tree
ui-wiki-class-skills = Habilidades
ui-wiki-class-budget = Aprender todas as habilidades custa { $learnAll } de { $points } pontos; todas as principais no nível 5 custam { $maxCores }.
ui-wiki-path-arms = Mestre de Armas
ui-wiki-path-combat = Combate
ui-wiki-path-elemental = Lâmina Elemental
ui-wiki-skill-kind-technic = Técnica
ui-wiki-skill-kind-magic = Magia
ui-wiki-skill-kind-passive = Passiva
ui-wiki-skill-core = Habilidade principal
ui-wiki-skill-requires = Requer
ui-wiki-skill-level = Nv. { $level }
ui-wiki-skill-cost = { $points ->
    [one] 1 ponto
   *[other] { $points } pontos
}
ui-wiki-or = ou
ui-wiki-trait-unlock = Aprende{ $power ->
    [0] {""}
   *[other] : poder { $power }
}, { $mp } MP
ui-wiki-trait-damage = +dano: +{ $power } de poder
ui-wiki-trait-more_damage = ++dano: +{ $power } de poder
ui-wiki-trait-more_effect = ++efeito: { $text }
ui-wiki-trait-most_damage = +++dano: +{ $power } de poder
ui-wiki-trait-target = +1 alvo (+{ $mp } MP)
ui-wiki-trait-critical = +{ $percent }% de crítico
ui-wiki-trait-echo = +{ $percent }% de eco
ui-wiki-trait-less_mp = −{ $mp } MP
ui-wiki-trait-much_less_mp = −−MP: −{ $mp } MP
ui-wiki-trait-status = +status: +{ $percent }% de chance
ui-wiki-trait-more_status = ++status: +{ $percent }% de chance
ui-wiki-trait-duration = +duração: +{ $seconds } s
ui-wiki-trait-more_duration = ++duração: +{ $seconds } s
ui-wiki-path-bow = Arco
ui-wiki-path-crossbow = Besta
ui-wiki-path-blowpipe = Zarabatana
ui-wiki-trait-heal = +cura: +{ $power } de poder
ui-wiki-trait-more_heal = ++cura: +{ $power } de poder
ui-wiki-trait-most_heal = +++cura: +{ $power } de poder
ui-wiki-path-bulwark = Baluarte
ui-wiki-path-light = Luz Sagrada
ui-wiki-path-grace = Graça
ui-wiki-trait-hit = +{ $hits } golpe (+{ $mp } MP)
ui-wiki-trait-more_hits = ++golpe: +{ $hits } golpes (+{ $mp } MP)
ui-wiki-path-fire = Fogo e Lava
ui-wiki-path-water = Água e Gelo
ui-wiki-path-wind = Vento e Raio
ui-wiki-path-earth = Terra e Sombra
ui-wiki-path-arcane = Arcano
