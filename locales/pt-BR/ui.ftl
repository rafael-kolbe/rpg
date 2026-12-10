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
ui-preview-revive = Volta com { $hp } HP
ui-preview-status = { $status } { $percent }%
ui-item-count = ×{ $count }
ui-popup-combo = { $hits }x COMBO { $amount }
ui-popup-miss = Miss
ui-popup-dodge = Esquiva perfeita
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
ui-status-well_rested = Bem Descansado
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
ui-log-mp-drained = { $target } perde { $amount } de MP
ui-log-revive = { $target } revive com { $hp } de HP
ui-log-poison = { $target } perde { $amount } de HP pelo veneno
ui-log-burn = { $target } perde { $amount } de HP pela queimadura
ui-log-regen = { $target } regenera { $amount } de HP
ui-log-miss = Miss em { $target }
ui-log-dodge = { $target } esquiva perfeitamente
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
ui-log-set-off = O equipamento de { $actor } dispara { $action } em { $target }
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
ui-map-keys = Setas andam · Tab escolhe o destino · Enter/Z usa · L observa · B missões · A embosca · Esc ou M menu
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
ui-node-temple = Descansar: cura a party, salva, e você volta aqui se cair
ui-shop-buy = Comprar
ui-shop-sell = Vender
ui-shop-nothing = Nada para vender.
ui-shop-keys = ↑↓ escolhe · ←/→ tipo · Enter/Z compra ou vende um · Tab compra ou vende · Esc sai
ui-shop-leave = Sair
ui-victory-title = Vitória!
ui-victory-xp = { $xp } de experiência
ui-victory-kalds = { $amount } { $amount ->
        [one] Kald
       *[other] Kalds
    }
ui-found-item = { $name } ×{ $count }
ui-level-up = { $name } chegou ao nível { $level }!
ui-mastery-up = { $name } chegou ao Mastery { $level }!
ui-defeat-title = Derrota…
ui-defeat-text = A party acorda no último templo, curada.
ui-rested-title = Descanso
ui-notice-title = Ainda não
ui-rested-text = A party está curada e o jogo foi salvo. Se cair, volta para cá.
ui-slept-title = Bem Descansado
ui-slept-text = A party está curada e bem descansada: Barreira, Barreira Mágica e Pressa por { $seconds } s de batalha, de uma luta para a outra.
ui-found-title = Encontrado
ui-party-xp = { $xp } / { $next } de experiência
ui-party-right_hand = Mão direita
ui-party-left_hand = Mão esquerda
ui-party-head = Cabeça
ui-party-chest = Peito
ui-party-legs = Pernas
ui-party-feet = Pés
ui-party-cape = Capa
ui-party-accessory = Acessório
ui-party-none = (nenhuma)
ui-party-no-actions = Nenhuma técnica ou magia ainda
ui-stat-attack = Ataque
ui-stat-defense = Defesa
ui-stat-magic-attack = Magia
ui-stat-magic-defense = Def. Mágica
ui-stat-precision = Precisão
ui-stat-evasion = Esquiva
ui-stat-defense-cut = Redução física
ui-stat-magic-defense-cut = Redução mágica
ui-stat-perfect-dodge = Esquiva perfeita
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
ui-node-inn = Dormir ({ $price } { $price ->
        [one] Kald
       *[other] Kalds
    } por membro): cura HP e MP, e Bem Descansado
ui-node-board = Ver as missões
ui-node-gather = Colher ({ $quest })
ui-node-look = Observar
ui-node-sealed = Fechado por enquanto.
ui-board-title = Quadro de missões
ui-board-empty = Nenhuma missão no quadro.
ui-board-accept = Aceitar
ui-board-active = Em andamento
ui-board-hand-in = Entregar
ui-board-keys = ↑↓ escolher · Enter/Z aceitar ou entregar · Esc fechar
ui-board-bring = Traga { $count } × { $item }
ui-board-dropped-by = Quem dropa
ui-board-where = Onde
ui-board-progress = Progresso
ui-board-reward = Recompensa
ui-quest-done = Missão concluída: { $name }
ui-paid-title = Missão entregue
ui-game-over-title = Game Over
ui-game-over-text = A party caiu. Continuar volta ao último ponto salvo.
ui-game-error-not_on_board = Essa missão não está neste quadro.
ui-game-error-rank_too_low = Seu rank na Guilda é baixo demais para isso.
ui-game-error-quest_taken = Você já pegou essa missão.
ui-game-error-unknown_skill = Essa não é uma habilidade desse herói.
ui-game-error-skill_at_max = Essa habilidade já está no nível máximo.
ui-game-error-prerequisites = Outra habilidade precisa subir antes.
ui-game-error-no_points = Pontos de Mastery insuficientes.
ui-game-error-not_trained_here = Este instrutor treina outras classes.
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
ui-wiki-rare-spawn = Aparição rara
ui-wiki-rare-spawn-text = { $place }: { $spots } ({ $chance } ao chegar); volta { $low }–{ $high } h depois de cair, para todos
ui-foe-common = Comum
ui-foe-elite = Elite
ui-foe-miniboss = Miniboss
ui-foe-boss = Chefe
ui-foe-summon = Invocado
ui-wiki-stat-strength = Força
ui-wiki-stat-dexterity = Destreza
ui-wiki-stat-agility = Agilidade
ui-wiki-col-power = Poder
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
ui-wiki-stat-weaponMagicAttack = Arma (mágica)
ui-wiki-stat-armorDefense = Armadura
ui-wiki-stat-armorMagicDefense = Armadura mágica
ui-wiki-stat-attack = Ataque
ui-wiki-stat-magicAttack = Ataque Mágico
ui-wiki-stat-defense = Defesa
ui-wiki-stat-magicDefense = Def. mágica
ui-wiki-stat-accuracy = Acerto base
ui-wiki-sizes = Dano por tamanho
ui-wiki-sizes-value = Pequeno { $small }% · Médio { $medium }% · Grande { $large }%
ui-wiki-stat-criticalChance = Chance de crítico
ui-wiki-stat-evasion = Esquiva
ui-wiki-stat-perfectDodge = Esquiva Perfeita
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
ui-wiki-slot-right_hand = Mão direita
ui-wiki-slot-left_hand = Mão esquerda
ui-wiki-slot-head = Cabeça
ui-wiki-slot-chest = Peito
ui-wiki-slot-legs = Pernas
ui-wiki-slot-feet = Pés
ui-wiki-slot-cape = Capa
ui-wiki-any-class = Qualquer
ui-wiki-tag-campaign = campanha
ui-wiki-tab-all = Todos
ui-wiki-tab-right_hand = Armas
ui-wiki-tab-left_hand = Escudos
ui-wiki-back-to-top = Voltar ao topo
ui-wiki-slot-accessory = Acessório
ui-wiki-title-whole = Wiki completa (sandbox)
ui-wiki-login = Entre na sua conta para ver a sua wiki.
ui-wiki-discovered-only = Aqui aparece só o que você já descobriu: monstros depois da primeira luta, itens e equipamentos que teve ou viu numa loja, as ações da sua party e os lugares por onde passou.
ui-wiki-status-about-poison = A cada 2 s, 5 + metade do nível + 3× a Magic de quem envenenou, de dano que nenhum elemento ou defesa muda.
ui-wiki-status-about-regen = Recupera 5% do HP máximo a cada 3 s.
ui-wiki-status-about-sleep = A barra de ATB para até levar dano ou o status acabar.
ui-wiki-status-about-silence = Não pode usar magias.
ui-wiki-status-about-exhaust = Não pode usar técnicas.
ui-wiki-status-about-haste = A barra de ATB enche duas vezes mais rápido. Substitui a Lentidão.
ui-wiki-status-about-slow = A barra de ATB enche na metade da velocidade. Substitui a Aceleração.
ui-wiki-status-about-barrier = O dano físico recebido cai pela metade.
ui-wiki-status-about-magic_barrier = O dano mágico recebido cai pela metade.
ui-wiki-status-about-well_rested = Uma noite na pousada: vale como Barreira, Barreira Mágica e Pressa juntas. Passa de uma batalha para a outra; o tempo só corre em batalha.
ui-wiki-status-about-distracted = O próximo golpe recebido causa 150% do dano e não pode ser esquivado. Acaba nesse golpe ou quando a própria barra de ATB enche.
ui-wiki-status-about-cover = Protege os aliados: um ataque de alvo único contra um deles tem 70% de chance de acertar quem protege.
ui-wiki-status-about-guard = Em guarda: cada golpe físico tem chance (15%) de causar só metade do dano.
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
ui-wiki-element-rule-undermines = Fraqueza menor (Lava → Morte, Sombra → Vida, Gelo → Plasma, Raio → Gravidade): 150 / 150 / 125 / 125%, para todo inimigo de tier 3 ter um counter.
ui-wiki-element-about-ghost = vence o próprio Fantasma (em vez de ser absorvido), e nenhum ataque Neutro o fere
ui-wiki-element-about-life = cada golpe devolve a quem bate 100% do dano causado por nível do elemento de quem bate (até 400%), acima do limite de 9999
ui-wiki-element-about-gravity = cada golpe tira Agilidade até o fim da batalha (um ponto a cada 120/100/80/60 de dano, pelo nível de quem bate); sem nenhuma, o alvo fica Sem Tempo
ui-wiki-element-about-plasma = cada golpe tenta de 1 a 4 status (pelo nível de quem bate) entre Veneno, Lentidão, Silêncio e Sono; a Sorte dos dois conta
ui-wiki-element-about-death = cada golpe tira MP e MP máximo até o fim da batalha (um ponto a cada 60/50/40/30 de dano, pelo nível de quem bate); MP máximo 0 é Morte
ui-wiki-element-rules = Regras
ui-wiki-element-rule-levels = Nível: o elemento de cada combatente vai de 1 a 4; golpes não têm nível. Quanto maior o nível do alvo, mais denso o seu elemento: sofre menos do que o vence e resiste mais a tiers abaixo. As relações andam em degraus de 25% e os tiers em degraus de 10%, então qualquer relação pesa mais que qualquer tier; nada passa de 200%.
ui-wiki-element-rule-relations = Vencer o elemento do alvo: 200 / 200 / 175 / 150% (alvo de nível 1 a 4). Um par: 200 / 175 / 150 / 150%. Se o elemento do alvo vence o do golpe, o alvo é imune, qualquer que seja o nível. Lava, Gelo, Raio e Sombra também vencem o que o parente de tier 1 vence (Lava → Vento, Gelo → Fogo, Raio → Terra, Sombra → Água), mas esse elemento de tier 1 não fica imune de volta: ele os atinge como um tier abaixo.
ui-wiki-element-rule-tiers = Um tier acima do alvo: 120 / 120 / 110 / 110%; dois: 140 / 130 / 120 / 120%. Um tier abaixo: 90 / 80 / 70 / 60%; dois: 80 / 70 / 60 / 50%.
ui-wiki-element-rule-same = O mesmo elemento é absorvido: o alvo recupera 25 / 50 / 75 / 100% do dano. Exceção: Fantasma contra Fantasma, que o vence.
ui-wiki-element-rule-neutral = Neutro (sem elemento) não se defende de nenhum elemento: todo golpe com elemento entra inteiro; um golpe sem elemento causa 100 / 75 / 50 / 50% nele (Neutro 1 a 4). Um golpe sem elemento bate como tier 1 sem relação, e não fere um Fantasma.
ui-popup-weak = Weak
ui-popup-status-resisted = Resist { $status }
ui-popup-status-immune = Immune { $status }
ui-status-timeless = Sem Tempo
ui-status-death = Morte
ui-wiki-status-about-timeless = Sem Agilidade (Gravidade): a barra de ATB congela e a ação já escolhida fica parada no ar. Ainda pode levar dano e ser curado. Dura a batalha inteira, mesmo depois de cair; a party toda Sem Tempo perde a luta.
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
ui-wiki-path-bow = Arco
ui-wiki-path-crossbow = Besta
ui-wiki-path-blowpipe = Zarabatana
ui-wiki-path-bulwark = Baluarte
ui-wiki-path-light = Luz Sagrada
ui-wiki-path-grace = Graça
ui-wiki-path-fire = Fogo e Lava
ui-wiki-path-water = Água e Gelo
ui-wiki-path-wind = Vento e Raio
ui-wiki-path-earth = Terra e Sombra
ui-wiki-path-arcane = Arcano

## Statuses of the Mastery Tree skills

ui-status-stun = Atordoamento
ui-wiki-status-about-stun = A barra ATB esvazia e para até acabar; um golpe não acorda.
ui-status-provoked = Provocado
ui-wiki-status-about-provoked = Os ataques e técnicas dele vão só em quem o provocou, mesmo com Cobrir.
ui-status-break = Break
ui-wiki-status-about-break = Defense 6% menor por acúmulo, até 5, até o fim da batalha.
ui-status-bleeding = Sangramento
ui-wiki-status-about-bleeding = Perde 10% do HP máximo a cada 3 s (no máximo 50 por vez), e a cura recebida cai pela metade.
ui-status-disease = Doença
ui-wiki-status-about-disease = A Luck dele não resiste mais a status, e até status a que é imune pegam, por parte do tempo. Passa a um aliado próximo quando ele cai.
ui-status-blind = Cegueira
ui-wiki-status-about-blind = Os ataques e técnicas dele perdem um quarto da Precisão. Magias não são afetadas.
ui-status-burn = Queimadura
ui-wiki-status-about-burn = A cada 3 s, dano de Fogo de 200 + 2× o nível + 3× a Magic de quem queimou (mais com Combustão e bônus de Fogo), reduzido pela Magic Defense (fraquezas e resistências de elemento e a Magic Barrier valem); Magic Defense 20% menor.
ui-status-freeze = Congelado
ui-wiki-status-about-freeze = A barra ATB para; o próximo golpe recebido causa o triplo de dano e quebra o gelo.
ui-status-electrified = Eletrificado
ui-wiki-status-about-electrified = Todo golpe recebido dispara um raio em outro do lado dele.
ui-status-shadow_bind = Elo Sombrio
ui-wiki-status-about-shadow_bind = O dano causado nele chega aos outros presos com uma parte, menos a cada golpe seguinte da mesma ação.
ui-status-weakened = Fraqueza
ui-wiki-status-about-weakened = O dano físico que ele causa é 20% menor.
ui-status-redemption = Redenção
ui-wiki-status-about-redemption = O dano que ele recebe vai para o Paladin que o redimiu.
ui-status-reflect_shield = Escudo Refletor
ui-wiki-status-about-reflect_shield = Parte do dano mirado nele volta para quem atacou, como dano Neutro.
ui-status-aegis = Égide
ui-wiki-status-about-aegis = Poupa um golpe mortal uma vez (fica com 1 HP), ao custo de 40% do MP máximo inicial. Drena MP; não acaba sozinha.
ui-status-blessing = Bênção
ui-wiki-status-about-blessing = Vitality e Spirit maiores, com tudo o que dão.
ui-status-mind_elevation = Mente Elevada
ui-wiki-status-about-mind_elevation = Magic maior.
ui-status-fortress = Fortaleza
ui-wiki-status-about-fortress = Defense e Magic Defense maiores.
ui-status-eagle_eye = Olho de Águia
ui-wiki-status-about-eagle_eye = Chance de crítico e Precisão maiores.
ui-status-quick_reload = Recarga Rápida
ui-wiki-status-about-quick_reload = A barra ATB enche mais rápido.
ui-status-steady_aim = Mira Firme
ui-wiki-status-about-steady_aim = Dano causado maior.
ui-status-light_step = Passo Leve
ui-wiki-status-about-light_step = Esquiva maior.
ui-status-camouflage = Camuflagem
ui-wiki-status-about-camouflage = Os inimigos o escolhem menos (nunca abaixo de 20% do normal).
ui-status-battle_cry = Grito de Guerra
ui-wiki-status-about-battle_cry = Dano físico causado maior.
ui-status-sacred_weapon = Arma Sagrada
ui-wiki-status-about-sacred_weapon = Os golpes simples viram Sagrados, e mais fortes.
ui-status-arcane_barrier = Barreira Arcana
ui-wiki-status-about-arcane_barrier = Dano recebido 50% menor; drena MP.
ui-status-unbreakable_oath = Juramento Inabalável
ui-wiki-status-about-unbreakable_oath = Nenhum status hostil pega, e o dano recebido é menor.
ui-status-elemental_seal = Selo Elemental
ui-wiki-status-about-elemental_seal = Golpes de um elemento o acertam mais forte, de qualquer um.
ui-status-sacred_veil = Véu Sagrado
ui-wiki-status-about-sacred_veil = Cargas que bloqueiam, cada uma, o próximo status hostil.
ui-status-element_aura = Aura Elemental
ui-wiki-status-about-element_aura = Defende e ataca com o seu elemento, e as magias desse elemento batem mais forte.
ui-status-serenity = Serenidade
ui-wiki-status-about-serenity = Recupera uma parte do MP máximo a cada 3 s.
ui-status-studied = Estudado
ui-wiki-status-about-studied = O dano de qualquer um o acerta mais forte.
ui-status-marked = Marcado
ui-wiki-status-about-marked = O dano à distância o acerta mais forte.
ui-status-steadfast = Brado Firme
ui-wiki-status-about-steadfast = Mais Defense e Magic Defense, e status hostis pegam menos vezes.
ui-status-impetus = Ímpeto
ui-wiki-status-about-impetus = Cargas: cada uma faz a próxima carga do ATB, a partir da barra vazia, encher duas vezes mais rápido.

## Mastery e instrutores

ui-mastery-level = Nv. { $level }/5
ui-trainer-title = Instrutor
ui-trainer-nobody = Ninguém da party treina aqui.
ui-trainer-spent = { $points } pontos gastos
ui-trainer-reset = Resetar a árvore ({ $price } kalds)
ui-node-trainer = Treinar

ui-wiki-tree-hint = Passe o mouse sobre uma habilidade: o que ela pede acende em laranja, com o nível exigido; o que ela libera, em verde.
ui-wiki-tree-opens = libera

## Mastery Tree choices: a short tag, and the numbers (on hover)

ui-wiki-trait-tag-unlock = aprender
ui-wiki-trait-tag-damage = +dano
ui-wiki-trait-tag-more_damage = ++dano
ui-wiki-trait-tag-most_damage = +++dano
ui-wiki-trait-tag-heal = +cura
ui-wiki-trait-tag-more_heal = ++cura
ui-wiki-trait-tag-most_heal = +++cura
ui-wiki-trait-tag-effect = +efeito
ui-wiki-trait-tag-more_effect = ++efeito
ui-wiki-trait-tag-status = +status
ui-wiki-trait-tag-more_status = ++status
ui-wiki-trait-tag-duration = +dur
ui-wiki-trait-tag-more_duration = ++dur
ui-wiki-trait-tag-target = +alvo
ui-wiki-trait-tag-more_target = ++alvo
ui-wiki-trait-tag-hit = +golpe
ui-wiki-trait-tag-more_hits = ++golpe
ui-wiki-trait-tag-critical = +crít
ui-wiki-trait-tag-echo = +eco
ui-wiki-trait-tag-more_critical = ++crít
ui-wiki-trait-tag-more_echo = ++eco
ui-wiki-trait-tag-less_mp = −MP
ui-wiki-trait-tag-much_less_mp = −−MP
ui-wiki-trait-unlock = Aprende a habilidade.
ui-wiki-skill-power = Poder { $power }
ui-wiki-skill-mp = { $mp } MP
ui-wiki-trait-damage = +{ $power } de poder
ui-wiki-trait-more_damage = +{ $power } de poder
ui-wiki-trait-most_damage = +{ $power } de poder
ui-wiki-trait-target = +1 alvo, +{ $mp } MP
ui-wiki-trait-more_target = +2 alvos, +{ $mp } MP
ui-wiki-trait-critical = +{ $percent }% de chance de crítico
ui-wiki-trait-echo = +{ $percent }% de eco
ui-wiki-trait-more_critical = +{ $percent }% de chance de crítico
ui-wiki-trait-more_echo = +{ $percent }% de eco
ui-wiki-trait-less_mp = −{ $mp } MP
ui-wiki-trait-much_less_mp = −{ $mp } MP
ui-wiki-trait-status = +{ $percent }% de chance
ui-wiki-trait-more_status = +{ $percent }% de chance
ui-wiki-trait-duration = +{ $seconds } s
ui-wiki-trait-more_duration = +{ $seconds } s
ui-wiki-trait-hit = +{ $hits } { $hits ->
    [one] golpe
   *[other] golpes
}, +{ $mp } MP
ui-wiki-trait-more_hits = +{ $hits } { $hits ->
    [one] golpe
   *[other] golpes
}, +{ $mp } MP

## Equipment slots and loot

ui-game-error-level_too_low = O nível do herói é baixo demais para isso.
ui-game-error-hands_full = Uma arma de duas mãos não deixa mão livre para o escudo.

## Equipment kinds and loot in the wiki

ui-wiki-kind-dagger = Adaga
ui-wiki-kind-sword = Espada
ui-wiki-kind-greatsword = Espada grande
ui-wiki-kind-spear = Lança
ui-wiki-kind-axe = Machado
ui-wiki-kind-mace = Maça
ui-wiki-kind-staff = Cajado
ui-wiki-kind-knuckle = Soqueira
ui-wiki-kind-katar = Katar
ui-wiki-kind-bow = Arco
ui-wiki-kind-crossbow = Besta
ui-wiki-kind-blowpipe = Zarabatana
ui-wiki-kind-unarmed = Desarmado
ui-wiki-kind-metal = Metal
ui-wiki-kind-leather = Couro
ui-wiki-kind-fabric = Tecido
ui-wiki-kind-heavy = Escudo pesado
ui-wiki-kind-sturdy = Escudo firme
ui-wiki-kind-light = Escudo leve
ui-wiki-col-kind = Tipo
ui-wiki-col-buy = Compra
ui-wiki-col-sell = Venda
ui-wiki-not-sold = Não é vendido: só drop
ui-wiki-kalds-range = { $low }–{ $high } Kalds
ui-wiki-col-sells-for = A loja paga
ui-wiki-loot-about = Partes de monstros e bugigangas: só servem para vender, em qualquer loja.
ui-wiki-quest-drop = { $name } (só durante a missão)

## The game menu

ui-menu = Menu (M)
ui-menu-items = Itens
ui-menu-skills = Habilidades
ui-menu-equip = Equipar
ui-menu-status = Status
ui-menu-world = Mapa do mundo
ui-menu-wiki = Wiki
ui-menu-config = Configuração
ui-menu-close = Fechar
ui-menu-back = Voltar
ui-menu-level = Nv. { $level }
ui-menu-next-level = Próximo nível
ui-menu-mastery-level = Mastery { $level }
ui-menu-pick-hero = De quem? Escolha um herói.
ui-menu-switch-hint = Q / E: outro herói
ui-menu-items-items = Itens
ui-menu-items-loot = Espólio
ui-menu-items-key = Itens-chave
ui-menu-items-hint = ←/→ trocam a aba. Escolha um item, depois em quem usar.
ui-menu-use-on = { $item } ({ $count }): em quem? Esc ao terminar.
ui-menu-items-none = Nada aqui.
ui-menu-equip-hint = Escolha um slot para ver o que cabe nele.
ui-menu-take-off = (tirar)
ui-menu-attributes = Atributos
ui-menu-battle-stats = Em batalha
ui-menu-gear = Equipamento
ui-menu-abilities = Técnicas e magias
ui-game-error-guest = Um convidado mantém o próprio equipamento e as próprias habilidades.
ui-menu-guest-skills = As habilidades de um convidado, nos níveis com que ele chegou: fixas enquanto ele viaja com a party.
ui-menu-guest-gear = Um convidado usa o próprio equipamento: não dá para trocar.
ui-menu-to-go = { $percent }% - faltam { $amount }
ui-menu-class = Classe
ui-mp-short = { $cost } MP
ui-power = Poder { $power }
ui-power-hits = Poder { $power } × { $hits }
ui-skills-show-needs = Ver pré-requisitos (L)
ui-skills-needs-hint = As habilidades exigidas estão acesas, com o nível que cada uma pede; navegue por elas com as setas. L volta.
ui-skills-points = Mastery { $level } · { $points } pontos
ui-skills-keys = Setas escolhem · Enter escolhe o nível · Tab aplica · C desfaz
ui-skills-undo = Desfazer
ui-skills-apply = Aplicar
ui-skills-hide-needs = Esconder pré-requisitos (L)
ui-config-credits = Créditos
ui-credit-game-icons = Ícones das habilidades
    .by = De Lorc, Delapouite e os demais autores de
ui-credit-generaluser-gs = Instrumentos das músicas e dos efeitos sonoros (GeneralUser GS)
    .by = De S. Christian Collins,
ui-volume-music = Música
ui-volume-effects = Efeitos sonoros
ui-volume-off = Desligado
ui-volume-percent = { $percent }%
ui-menu-vs-size = Dano em { $size }
ui-size-small = pequeno
ui-size-medium = médio
ui-size-large = grande
ui-menu-items-equipment = Equipamentos
ui-menu-loot-about = Só serve para vender: uma loja paga { $price } Kalds por um.
ui-menu-guest = Convidado
ui-menu-gear-effects = Efeitos do equipamento
ui-menu-gear-effects-none = Nenhum bônus ou efeito.
ui-menu-size-damage = Dano pelo tamanho do inimigo
ui-battle-size = Tamanho: { $size }
ui-wiki-section-instances = Lugares
ui-wiki-col-nodes = Pontos
ui-wiki-node-path = Caminho
ui-wiki-node-exit = Saída
ui-wiki-node-battle = Luta
ui-wiki-node-chest = Baú
ui-wiki-node-npc = Alguém para conversar
ui-wiki-node-shop = Loja
ui-wiki-node-temple = Templo
ui-wiki-node-trainer = Instrutor
ui-wiki-node-inn = Pousada
ui-wiki-node-sealed = Fechado por ora
ui-wiki-node-gather = Ponto de coleta
ui-wiki-node-leads-to = Leva a
ui-wiki-node-scenes = Cenas da história
ui-wiki-node-talks = { $name } ({ $count ->
    [one] 1 conversa
   *[other] { $count } conversas
})
ui-wiki-node-quests = Missões
ui-wiki-node-banter = Conversas da party
ui-wiki-node-monsters = Monstros
ui-wiki-node-boss = Luta de chefe
ui-wiki-node-unknown = { $count ->
    [one] 1 ainda não enfrentado
   *[other] { $count } ainda não enfrentados
}
ui-wiki-monster-level = { $name } (Nv. { $level })
ui-wiki-node-thoughts = Olhar ao redor
ui-wiki-node-unseen = { $count ->
    [one] 1 ainda não vista
   *[other] { $count } ainda não vistas
}
ui-modifier-power = { $value } de Poder
ui-modifier-targets = { $value } Alvos
ui-modifier-hits = { $value } Golpes
ui-modifier-mp = { $value } MP
ui-modifier-critical = { $value }% de Chance de Crítico
ui-modifier-echo = { $value }% de Eco
ui-modifier-percent = { $value }% de Efeito
ui-modifier-seconds = { $value } s de Duração
ui-modifier-amount = { $value } de Quantidade
ui-modifier-statuses = { $value } Status
ui-shop-category-items = Itens
ui-shop-category-armor = Armaduras
ui-shop-category-accessories = Acessórios
ui-shop-category-tools = Ferramentas
ui-shop-category-loot = Loot
ui-shop-costs = Custa { $price } Kalds
ui-shop-pays = A loja paga { $price } Kalds
ui-shop-owned = Você tem { $owned }
ui-shop-wearers = Quem pode usar: { $heroes }
ui-shop-nobody-wears = Ninguém da party pode usar.
ui-shop-loot-about = Só serve para vender.
ui-shop-category-weapon-dagger = Adagas
ui-shop-category-weapon-sword = Espadas
ui-shop-category-weapon-greatsword = Espadões
ui-shop-category-weapon-spear = Lanças
ui-shop-category-weapon-axe = Machados
ui-shop-category-weapon-mace = Maças
ui-shop-category-weapon-staff = Cajados
ui-shop-category-weapon-knuckle = Soqueiras
ui-shop-category-weapon-katar = Katares
ui-shop-category-weapon-bow = Arcos
ui-shop-category-weapon-crossbow = Bestas
ui-shop-category-weapon-blowpipe = Zarabatanas
ui-shop-category-armor-metal = Armaduras de metal
ui-shop-category-armor-leather = Armaduras de couro
ui-shop-category-armor-fabric = Roupas de tecido
ui-shop-category-shield-heavy = Escudos pesados
ui-shop-category-shield-sturdy = Escudos resistentes
ui-shop-category-shield-light = Escudos leves
ui-shop-group-weapons = Armas
ui-shop-group-armor = Armaduras
ui-shop-group-shields = Escudos
ui-shop-group-other = Outros

# Calculadora de dano (wiki)
ui-wiki-section-calculator = Calculadora de dano
ui-calc-about = Quanto um herói de uma classe causa e recebe, pelos números da própria batalha: cada passo da fórmula, com a faixa da rolagem, a chance de acertar e o crítico (ou o eco) à parte. O monstro está inteiro: sem buffs, sem status.
ui-calc-class = Classe
ui-calc-level = Nível
ui-calc-skill = Habilidade usada
ui-calc-basic-attack = Ataque básico
ui-calc-monster = Monstro
ui-calc-no-monster = Alvo neutro (sem Defesa, médio)
ui-calc-gear = Equipamento
ui-calc-none = —
ui-calc-attributes = Atributos
ui-calc-attributes-auto = Crescimento da classe
ui-calc-attributes-manual = Distribuídos à mão
ui-calc-points-left = { $left } de { $points } pontos para distribuir
ui-calc-mastery = Build da Mastery
ui-calc-mastery-spent = { $spent } de { $points } pontos de Mastery gastos
ui-calc-learned = { $learned }/{ $skills }
ui-calc-skill-level = Nível de { $skill }
ui-calc-level-short = Nv { $level }
ui-calc-damage = Dano
ui-calc-range = { $min }–{ $max }
ui-calc-blows = { $blows } { $blows ->
        [one] uso
       *[other] usos
    }
ui-calc-never = Nunca
ui-calc-absorbs = Absorve: cura { $percent }%
ui-calc-extra = { $percent }% de chance, { $damage }% de dano: { $min }–{ $max }
ui-calc-steps = Passo a passo
ui-calc-step-attack = Ataque
ui-calc-step-magic-attack = Ataque Mágico
ui-calc-step-power = Poder
ui-calc-step-defense = Defesa do alvo
ui-calc-step-magic-defense = Defesa Mágica do alvo
ui-calc-step-after = Depois da defesa
ui-calc-step-bonus = Bônus (reforços, buffs, passivas)
ui-calc-step-secondary = Atributo secundário
ui-calc-step-unlit = Sem Queimadura para absorver
ui-calc-step-size = Arma × tamanho
ui-calc-step-weakness = Bônus na fraqueza
ui-calc-step-element = Elemento
ui-calc-step-barrier = Barreira
ui-calc-step-cut = Reduções (proteções, auras, cada uma sobre o que sobra)
ui-calc-step-damage = Dano por golpe (rolagem ±15%)
ui-calc-step-hits = Golpes
ui-calc-step-hit = Chance de acertar
ui-calc-step-dodge = Esquiva perfeita
ui-calc-step-critical = Crítico
ui-calc-step-echo = Eco
ui-calc-step-to-fall = Para derrubar
ui-calc-taken = O que ele faz com você
ui-calc-taken-about = Os ataques do monstro contra este herói, com este equipamento e estes atributos ({ $hp } de HP).
ui-calc-taken-none = Ele não tem ataque que cause dano.
ui-calc-against = Contra todos os monstros
ui-calc-against-none = Nenhum monstro para mostrar.
ui-calc-col-hp = HP
ui-calc-col-hit = Acerto
ui-calc-col-critical = Crítico / eco
ui-calc-col-to-fall = Para derrubar
ui-calc-problem-unknown = Nenhum herói dessa classe, ou monstro inexistente.
ui-calc-problem-skill_does_not_fit = A habilidade não está na build, ou não serve com esse equipamento (tipo de arma, escudo).
ui-calc-problem-no_damage = Essa habilidade não causa dano.

# Gear effects (engine passives) and races
ui-passive-guard = Chance de Guarda +{ $percent }%
ui-passive-size_reading = Penalidade de Tamanho −{ $points }
ui-passive-counterattack = Chance de Contra-ataque +{ $percent }%
ui-passive-toughness = Defesa +{ $defense }%, Defesa Mágica +{ $magicDefense }%
ui-passive-element_ward = Dano de { $element } Recebido −{ $percent }%
ui-passive-status_chance = Chance de Status +{ $percent }%
ui-passive-status_resist = Resistência a Status +{ $percent }%
ui-passive-damage_vs_afflicted = Dano em Inimigos Afetados +{ $percent }%
ui-passive-damage_vs_element = Dano em Inimigos de { $element } +{ $percent }%
ui-passive-heal_received = Cura Recebida +{ $percent }%
ui-passive-protective_aura = Dano Recebido pelos Aliados −{ $percent }%
ui-passive-martyrdom = Defesas Abaixo de Metade do HP +{ $percent }%
ui-passive-echo_chance = Chance de Eco +{ $percent }%
ui-passive-status_boost = { $kind ->
        [burn] Dano de { $status } +{ $percent }%
       *[other] Dano em Inimigos com { $status } +{ $percent }%
    }
ui-passive-damage_vs_race = Dano em { $race } +{ $percent }%
ui-passive-damage_vs_size = Dano em Inimigos de Tamanho { $size } +{ $percent }%
ui-passive-damage_vs_boss = Dano em Chefes +{ $percent }%
ui-passive-race_ward = Dano Recebido de { $race } −{ $percent }%
ui-passive-ranged_ward = Dano à Distância Recebido −{ $percent }%
ui-passive-auto_cast = Lança { $action } ao Atacar ({ $percent }%)
ui-passive-cast_when_hit = Lança { $action } ao Ser Atingido ({ $percent }%)
ui-passive-drain = { $mp ->
        [0] Dreno de HP { $hp }%
       *[other] { $hp ->
            [0] Dreno de MP { $mp }%
           *[other] Dreno de HP { $hp }%, de MP { $mp }%
        }
    }
ui-passive-thorns = Dano Corpo a Corpo Devolvido { $percent }%
ui-passive-thrift = Custo de MP −{ $percent }%
ui-passive-channel = Chance de Metade do MP { $percent }%
ui-passive-triumph = { $mp ->
        [0] HP por Derrubada { $hp }%
       *[other] { $hp ->
            [0] MP por Derrubada { $mp }%
           *[other] HP por Derrubada { $hp }%, MP { $mp }%
        }
    }
ui-passive-frailty = Dano Recebido +{ $percent }%
ui-passive-misfortune = Cai em { $status } ao Agir ({ $percent }%)
ui-passive-full_revival = Revive com HP e MP Cheios
ui-bounty = { $item } de { $race } ({ $chance })
race-humanoid = Humanoides
race-beast = Feras
race-winged_beast = Feras Aladas
race-reptile = Répteis
race-aquatic = Aquáticos
race-insect = Insetos
race-plant = Plantas
race-amorphous = Amorfos
race-undead = Mortos-vivos
race-spirit = Espíritos
race-demon = Demônios
race-celestial = Celestiais
race-dragon = Dragões
race-elemental = Elementais
race-construct = Constructos
ui-wiki-stat-hpPercent = HP máx.
ui-wiki-stat-mpPercent = MP máx.
ui-wiki-stat-criticalDamage = Dano crítico
ui-wiki-stat-precision = Precisão
ui-wiki-col-race = Raça
ui-wiki-col-size = Tamanho
ui-piece-classes = Quem usa: { $classes }
ui-gear-effects = Efeitos
ui-gear-set = Conjunto: { $name }
ui-gear-set-bonus = Com todas as peças:
