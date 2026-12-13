# V04-P5 아이템 원장과 검증 범위

2026-12-13 KST · [아이템 정의](../crates/aihack-content/src/data/items.toml) · [열거형](../crates/aihack-core/src/domain/item.rs) · [표본 생성](../tests/v04_p5.rs) · [설계](../DESIGN_DECISIONS.md)

## 판정 기준

- [NetHack 3.6.7 Guidebook](https://www.nethack.org/v367/Guidebook.html)의 Objects와 Identify를 대조했다. 저주 장비의 일반적인 제거 제한, 감정에 따른 개체 상태와 잔량 공개를 반영했다. 일반 상태를 생략할 수 있는 원작 옵션과 달리 AIHack 캠페인은 확인한 uncursed를 명시한다. 조작과 자동 종류 식별은 기존 캠페인 규칙을 유지하고 효과가 막힌 변신 물약은 종류를 새로 공개하지 않는다.
- 130개 ID의 런타임 등록 및 TOML 대조. 외형 풀 84종과 고정 종류 46종이다. 외형 풀의 이름은 종류 발견이나 직업별 사전 지식으로 바뀐다. 고유 아티팩트는 고유 이름이 우선한다. BUC·강화 또는 사용 횟수는 개체별로 확인한다. [저장 경계](../crates/aihack-runtime/src/save.rs)는 기존 개체 필드를 복원한다. 표의 저장 유형은 V4 캠페인 공통이고 구형 V1에서는 허용 종류만 사용한다.
- [생성기](../crates/aihack-runtime/src/bootstrap.rs)의 13직업 × seed 42·7·1234·0, 총 52개 캠페인에서 생성된 개체를 기반으로 집계했다. G는 직업 키트·층·용기에서 실제 생성 확인, R은 별도 경로가 코드에 존재, U는 캠페인에서 자연 획득 경로 미확인이다. 배치는 획득·사용 보증이 아니다. kit은 해당 직업의 시작 소지품, shop은 미결제 표본이다.
- G 99종. 최초 생성에서 관측되지 않은 31종 중 [소원 목록](../crates/aihack-runtime/src/systems/projectiles.rs) 5종과 [시체](../crates/aihack-runtime/src/systems/death.rs) 2종은 별도 공급 경로가 있다. 나머지 24종은 P6 도달성 대조 대상으로 이관한다. 임의 엔진 Wish 주입과 연금술에 필요한 미확인 재료는 자연 획득으로 세지 않았다. 수치·효과는 등록 정의와 소비자 위치를 나타내며 개별 효과의 전수 플레이 판정은 아니다.
- 명령 경로는 [P4 대장](V04_P4_COMMANDS.md)과 함께 읽는다. 파일명은 crates/aihack-runtime/src/systems 아래 모듈이고 world는 상위 world.rs다. [도구·용기](../tests/stage3_p9.rs), [착용·저항](../tests/stage2_p8.rs), [완드·주문·장신구](../tests/stage6_p12.rs), [미결제·변환](../tests/audit37_remediation.rs)의 서로 다른 경계를 검증한다.

## 감사 48 시정 범위

[감사 48](audit/audit_report_48.md)의 F 표본으로 저주 장착 1·2개와 해제·미장착 대조, 51·52칸의 미상·감정 쌍, 기존 채무 유무에 따른 1·2개 습득 및 사용·반환·결제를 확인한다. 거절 전후 전체 저장 불변, 승인 시 수량·장비·지식·채무·금액·턴·RNG와 입력 후 복구 일치를 기준으로 한다. [시정 결과](audit/audit_report_48_remediation.md)를 별도 기록했다. [재감사 49](audit/audit_report_49.md)에서 세 건 모두 종결했다. 아래는 최초 구현 기록이다.

## 구현과 판정 근거

- **종류와 개체** — 같은 외형의 화염 완드 두 개에서 하나만 감정했다. 이름은 함께 바뀌고 잔량 4와 BUC는 한 개에만 공개된다. 다른 한 개를 사용하면 원시 이벤트는 잔량 1을 유지하고 공개 이력은 방향만 표시한다. 충전은 잔량 지식만 부여한다. 미감정 완드의 빈 상태는 사용 전 메뉴로 구분되지 않으며 빈 완드 거절은 저장 전체가 불변이다. 감정한 0은 표기하되 사용 후보에서 제외한다.
- **G06과 장비** — N, seed 42, Windows ConPTY 60×24, Enter → 1 → w → a → i → a → Esc → S → Q → y. 목록에서 [a] long sword (weapon) +0 uncursed, 상세에서 a x1 long sword와 상태, 저장 V4 턴 1과 RNG draws 1을 확인했다. terminal.log의 detail=false는 화면 차분에서 제목 첫 글자 I가 다시 전송되지 않아 단순 문자열 검색이 실패한 것이다. terminal.ansi의 9행 2열부터 tem action, 14~15행 이름·상태와 [전체 화면 회귀](../apps/aihack-tui/tests/ma2_play.rs)의 제목·목록·상세·빠른 저장 복원을 별도로 확인했다. 실물 키보드는 비차단 후속이다. F에서 저주 교체 거절과 부식에 따른 실효 AC 차이도 확인했다.
- **소모와 용기** — F, 변신 차단과 해제, 부식 상태가 다른 묶음 줍기, 투척 분할, 가방 이동 후 부분 지식 병합과 무게, 충전 → 감정 → 사용 → 보관 → 회수 → 드롭 → 줍기 → 소진을 대조했다. 병합 후 양쪽 모두 아는 속성만 보존한다. 회복이 발동하고 최대 HP로 순증이 없는 경우에는 기존 자동 식별 계약이 적용된다.
- **상점과 표시** — F, Mines 1 미결제 바닥 상품의 원점포·가격 → 줍기 → Main 2에서 원점포 유지 → 복귀·결제 → 재로드를 대조했다. UI 내부 Buy는 외형으로 실행하고 미확인 종류를 담은 Buy는 AI와 F9에서 숨긴다. 발견 뒤 후보에 돌아온다. 미결제 사용·침지는 기존 Audit 37 회귀로 대조했다. 내부 Observation·저장·이벤트 원본은 공개 DTO가 아니다.
- **저장** — JSON 왕복 전후 바이트 전체, revision과 공개 관측을 대조했다. 구조체 직접 비교 시 8개 사례가 달랐고 모두 [AttackProfile.name](../crates/aihack-core/src/domain/combat.rs)의 serde(skip)만 달랐다. verify.log에 진단 원본을 남겼다. 저장 형식은 바꾸지 않았다.

## 실행 기록

2026-12-13 KST, Windows x64. target/v04/P5와 .antigravity/archive/20261213-8a7467b96a23-V04-P5/evidence.zip에 보존한다. [기존 검증](V04_P4_COMMANDS.md) 및 감사 46·47 ZIP, 분수 저장과 A42 구형 V1 표본은 변경하지 않았다. P4 대장에는 재감사 결론 링크만 덧붙였다.

- red.log에서 5건 실패, red-ui.log에서 G06 실패, p5.log에서 미식별 Buy 노출 1건 실패를 각각 확보했다. green.log는 보강한 11건 전부 통과했다. verify-ui.log는 60열 화면 구분 검사 통과다.
- root.log의 통합 대상 34개 중 260건 통과, 1건 실패. 기존 campaign_p5에서 uncursed의 부분 문자열을 저주로 판단했다. 원본 campaign_p5.before.rs를 남기고 해당 두 ID의 감정 전후 전체 행을 대조했다. 수정한 검사와 상점·공개 명령 변경 관련 8개 대상 67건 재실행이 전부 통과했다(retest.log). 두 실행은 중복되며 전체 워크스페이스 재실행 수치가 아니다.
- tui-final.log 55건, docs.log 14건 통과. Classic 디버그 빌드, 관련 4개 패키지 전체 타깃과 변경한 루트 테스트 Clippy 경고 오류화, 서식 및 diff 공백 검사를 수행했다. 독립 감사와 P6 자연 진행 판정은 남아 있다.

~~~powershell
cargo test --locked -p aihack --test v04_p5 -- --nocapture --test-threads=1
cargo test --locked -p aihack-tui
cargo test --locked -p aihack --test campaign_p5 --test campaign_p6 --test ui_debug --test v04_p4 --test audit44_remediation --test ui_effect_projection --test llm_transport --test stage1_fixes
cargo test --locked -p aihack --test audit37_remediation --test save_load --test save_validation --test r8_documentation
~~~

[P6 후속 조사](V04_P6_CATALOG.md)에서 U 중 BroadSword의 고유품 지급을 확인했다. 아래 수치는 최초 52개 생성 표본 기준이다.

## 130종 분류

|ID|Rust 종류|분류|획득 근거|이름 지식|대표 입력·소비자|등록 효과·속성|
|---|---|---|---|---|---|---|
|item.weapon.dagger|Dagger|G|Mines 1, kit Archeologist, kit Mage, kit Rogue 외 2곳|고정|w/t · combat, projectiles|피해 1d4|
|item.weapon.short_sword|ShortSword|G|Main 3, Mines 1, kit Rogue, kit Samurai 외 1곳|고정|w/t · combat, projectiles|피해 1d6|
|item.weapon.mace|Mace|G|Mines 2, Quest 3, kit Cleric, kit Priest|고정|w/t · combat, projectiles|피해 1d6|
|item.food.ration|FoodRation|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 28곳|고정|f/t · items, pets|영양 800|
|item.potion.healing|PotionHealing|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 24곳|외형|q/v · items, dip|heal_1d8_plus_4|
|item.potion.extra_healing|PotionExtraHealing|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|q/v · items, dip|heal_2d8_plus_8|
|item.potion.cure|PotionCure|G|Main 4, Mines 1|외형|q/v · items, dip|cure_status|
|item.wand.magic_missile|WandMagicMissile|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 11곳|외형|z · projectiles|magic_missile, 사용량 3|
|item.wand.fire|WandFire|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 10곳|외형|z · projectiles|fire, 사용량 4|
|item.scroll.reveal|ScrollReveal|G|kit Mage, kit Ranger, kit Scout|외형|r · items|reveal|
|item.scroll.identify|ScrollIdentify|G|Main 2 shop, kit Archeologist, kit Cleric, kit Monk 외 1곳|외형|r → Identify · items|identify|
|item.scroll.teleport|ScrollLevelTeleport|U|구형 Main 1 배치|외형|r · items|teleport|
|item.scroll.charging|ScrollCharging|G|Main 2, Main 5, kit Mage|외형|r · items|charging|
|item.scroll.enchant_weapon|ScrollEnchantWeapon|G|Main 1|외형|r · items|enchant_weapon|
|item.scroll.enchant_armor|ScrollEnchantArmor|G|Main 3, Mines 1 shop|외형|r · items|enchant_armor|
|item.scroll.remove_curse|ScrollRemoveCurse|G|Main 2, kit Cleric, kit Priest|외형|r · items|remove_curse|
|item.weapon.rock|Rock|G|kit Ranger, kit Scout|고정|t · projectiles|피해 1d3|
|item.armor.leather|ArmorLeather|G|kit Archeologist, kit Barbarian, kit Knight, kit Rogue 외 1곳|고정|e/x · items, combat|AC 보너스 1|
|item.armor.chain_mail|ArmorChainMail|G|Mines 2|고정|e/x · items, combat|AC 보너스 3|
|item.ring.poison_resistance|RingPoisonResistance|G|Mines 1|외형|P/T/x · world, items|poison_resistance, 효과 poison|
|item.ring.fire_resistance|RingFireResistance|G|Main 4|외형|P/T/x · world, items|fire_resistance, 효과 fire|
|item.ring.protection|RingProtection|G|Main 2 shop, Mines 2, container|외형|P/T/x · world, items|protection, 효과 protection, AC 보너스 1|
|item.corpse.jackal|CorpseJackal|R|자칼 사망 시 생성|고정|f/O · items, altar|영양 50|
|item.quest.ascension|AmuletAscension|G|Gehennom 4|고정|귀환/O · ascension, altar|승천 목표|
|item.armor.small_shield|ArmorShield|G|Main 2, kit Cleric, kit Knight, kit Valkyrie|고정|e/x · items, combat|AC 보너스 1|
|item.armor.iron_helm|ArmorHelm|G|Mines 1, Quest 3|고정|e/x · items, combat|AC 보너스 1|
|item.armor.cloak_protection|ArmorCloak|G|Main 2 shop, Main 5, Quest 3, kit Mage 외 4곳|고정|e/x · items, combat|AC 보너스 1|
|item.armor.leather_gloves|ArmorGloves|G|Main 3, Mines 1 shop, kit Monk|고정|e/x · items, combat|AC 보너스 1|
|item.armor.low_boots|ArmorBoots|G|Main 6, kit Scout|고정|e/x · items, combat|AC 보너스 1|
|item.amulet.esp|AmuletEsp|G|Mines 2, Quest 3|외형|P/x · world, items|효과 telepathy, AC 보너스 0|
|item.potion.speed|PotionSpeed|G|Main 4, kit Monk, kit Samurai|외형|q/v · items, dip|speed|
|item.potion.blindness|PotionBlindness|U|표본 미발견|외형|q/v · items, dip|blindness|
|item.potion.confusion|PotionConfusion|U|표본 미발견|외형|q/v · items, dip|confusion|
|item.potion.hallucination|PotionHallucination|U|속도+혼란 연금술, 재료 미확인|외형|q/v · items, dip|hallucination|
|item.potion.invisibility|PotionInvisibility|G|kit Rogue|외형|q/v · items, dip|invisibility|
|item.potion.levitation|PotionLevitation|U|표본 미발견|외형|q/v · items, dip|levitation|
|item.corpse.generic|Corpse|R|전투 사망 시 생성|고정|f/O · items, altar|영양 100|
|item.tool.skeleton_key|SkeletonKey|G|Main 1, Quest 3|고정|a · tools|unlock|
|item.tool.lock_pick|LockPick|G|Main 5, container, kit Rogue|고정|a · tools|unlock|
|item.tool.pick_axe|PickAxe|G|Main 2, Mines 1, kit Archeologist|고정|a · tools|dig|
|item.tool.dwarvish_mattock|DwarvishMattock|G|Main 4|고정|a · tools|dig|
|item.tool.tin_whistle|TinWhistle|G|Main 2|고정|a · tools|music|
|item.tool.oil_lamp|OilLamp|G|Main 1, Mines 1, kit Archeologist|고정|a · tools|light, 사용량 150|
|item.tool.blindfold|Blindfold|G|Main 3, Quest 3, kit Monk|고정|a · tools|blindfold|
|item.tool.unicorn_horn|UnicornHorn|G|Main 4, Mines 2|고정|a · tools|magic|
|item.tool.sack|Sack|G|Main 1, Mines 1, kit Archeologist, kit Rogue|고정|C · containers|container, 용량 200|
|item.tool.bag_of_holding|BagOfHolding|G|Main 3, Sokoban 4|고정|C · containers|container, 용량 400|
|item.tool.chest|Chest|G|Main 2, Mines 2|고정|C · containers|container, 용량 500|
|item.potion.water|PotionWater|G|Main 1, Main 3, Main 5, container 외 1곳|고정|q/v · items, dip|water|
|item.scroll.blank|ScrollBlank|G|Main 2|고정|r · items|blank|
|item.weapon.long_sword|LongSword|G|kit Knight, kit Valkyrie|고정|w/t · combat, projectiles|피해 1d8|
|item.weapon.katana|Katana|G|Quest 3, kit Samurai|고정|w/t · combat, projectiles|피해 1d10|
|item.weapon.battle_axe|BattleAxe|G|kit Barbarian|고정|w/t · combat, projectiles|피해 1d8|
|item.weapon.quarterstaff|Quarterstaff|G|Quest 3, kit Wizard|고정|w/t · combat, projectiles|피해 1d6|
|item.weapon.broad_sword|BroadSword|U|표본 미발견|고정|w/t · combat, projectiles|피해 2d4|
|item.spellbook.force_bolt|SpellbookForceBolt|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|force_bolt, 사용량 3|
|item.spellbook.magic_missile|SpellbookMagicMissile|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 10곳|외형|r/Z · spells|magic_missile, 사용량 3|
|item.spellbook.fireball|SpellbookFireball|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|fireball, 사용량 3|
|item.spellbook.cone_of_cold|SpellbookConeOfCold|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|cone_of_cold, 사용량 3|
|item.spellbook.lightning_bolt|SpellbookLightningBolt|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|lightning_bolt, 사용량 3|
|item.spellbook.finger_of_death|SpellbookFingerOfDeath|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|finger_of_death, 사용량 2|
|item.spellbook.heal|SpellbookHeal|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|heal, 사용량 3|
|item.spellbook.extra_healing|SpellbookExtraHealing|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|extra_healing, 사용량 3|
|item.spellbook.cure_sickness|SpellbookCureSickness|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|cure_sickness, 사용량 3|
|item.spellbook.stone_to_flesh|SpellbookStoneToFlesh|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|stone_to_flesh, 사용량 3|
|item.spellbook.detect|SpellbookDetect|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|detect, 사용량 3|
|item.spellbook.identify|SpellbookIdentify|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|identify_spell, 사용량 3|
|item.spellbook.magic_mapping|SpellbookMagicMapping|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|magic_mapping, 사용량 3|
|item.spellbook.detect_treasure|SpellbookDetectTreasure|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|detect_treasure, 사용량 3|
|item.spellbook.sleep|SpellbookSleep|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|sleep_spell, 사용량 3|
|item.spellbook.confuse_monster|SpellbookConfuseMonster|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|confuse_monster, 사용량 3|
|item.spellbook.charm_monster|SpellbookCharmMonster|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|charm_monster, 사용량 3|
|item.spellbook.slow_monster|SpellbookSlowMonster|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|slow_monster, 사용량 3|
|item.spellbook.remove_curse|SpellbookRemoveCurse|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 10곳|외형|r/Z · spells|remove_curse_spell, 사용량 3|
|item.spellbook.protection|SpellbookProtection|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|protection, 사용량 3|
|item.spellbook.turn_undead|SpellbookTurnUndead|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|turn_undead, 사용량 3|
|item.spellbook.create_familiar|SpellbookCreateFamiliar|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|create_familiar, 사용량 3|
|item.spellbook.jumping|SpellbookJumping|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|jumping, 사용량 3|
|item.spellbook.haste_self|SpellbookHasteSelf|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|haste_self, 사용량 3|
|item.spellbook.teleport_away|SpellbookTeleportAway|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|teleport_away, 사용량 3|
|item.spellbook.knock|SpellbookKnock|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|knock, 사용량 3|
|item.spellbook.wizard_lock|SpellbookWizardLock|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|wizard_lock, 사용량 3|
|item.spellbook.dig|SpellbookDig|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|r/Z · spells|dig_spell, 사용량 3|
|item.wand.cold|WandCold|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 10곳|외형|z · projectiles|cold, 사용량 5|
|item.wand.lightning|WandLightning|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|z · projectiles|lightning, 사용량 5|
|item.wand.sleep|WandSleep|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 10곳|외형|z · projectiles|sleep, 사용량 6|
|item.wand.digging|WandDigging|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|z · projectiles|digging, 사용량 6|
|item.wand.teleport|WandTeleport|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|z · projectiles|teleport, 사용량 5|
|item.wand.polymorph|WandPolymorph|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|z · projectiles|polymorph, 사용량 4|
|item.wand.cancellation|WandCancellation|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|z · projectiles|cancellation, 사용량 4|
|item.wand.death|WandDeath|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|z · projectiles|death, 사용량 3|
|item.wand.wishing|WandWishing|G|Gehennom 1|외형|z → Wish · projectiles|wishing, 사용량 3|
|item.wand.striking|WandStriking|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|z · projectiles|striking, 사용량 6|
|item.wand.slow_monster|WandSlowMonster|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|z · projectiles|slow_monster, 사용량 6|
|item.wand.speed_monster|WandSpeedMonster|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|z · projectiles|speed_monster, 사용량 6|
|item.wand.opening|WandOpening|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|z · projectiles|opening, 사용량 6|
|item.wand.locking|WandLocking|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|z · projectiles|locking, 사용량 6|
|item.wand.make_invisible|WandMakeInvisible|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|z · projectiles|make_invisible, 사용량 5|
|item.wand.create_monster|WandCreateMonster|G|Gehennom 1, Gehennom 2, Gehennom 3, Gehennom 4 외 9곳|외형|z · projectiles|create_monster, 사용량 6|
|item.ring.cold_resistance|RingColdResistance|U|표본 미발견|외형|P/T/x · world, items|cold_resistance, 효과 cold|
|item.ring.shock_resistance|RingShockResistance|U|표본 미발견|외형|P/T/x · world, items|shock_resistance, 효과 shock|
|item.ring.sleep_resistance|RingSleepResistance|U|표본 미발견|외형|P/T/x · world, items|sleep_resistance, 효과 sleep|
|item.ring.invisibility|RingInvisibility|U|표본 미발견|외형|P/T/x · world, items|invisibility, 효과 invisibility|
|item.ring.levitation|RingLevitation|U|표본 미발견|외형|P/T/x · world, items|levitation, 효과 levitation|
|item.ring.conflict|RingConflict|U|표본 미발견|외형|P/T/x · world, items|conflict, 효과 conflict|
|item.ring.searching|RingSearching|G|kit Wizard|외형|P/T/x · world, items|searching, 효과 searching|
|item.ring.teleport_control|RingTeleportControl|U|표본 미발견|외형|P/T/x · world, items|teleport_control, 효과 teleport_control|
|item.ring.see_invisible|RingSeeInvisible|U|표본 미발견|외형|P/T/x · world, items|see_invisible, 효과 see_invisible|
|item.amulet.life_saving|AmuletLifeSaving|R|소원 목록|외형|P/x · world, items|life_saving, 효과 life_saving, AC 보너스 0|
|item.amulet.reflection|AmuletReflection|G|Quest 3, Sokoban 4|외형|P/x · world, items|reflection, 효과 reflection, AC 보너스 0|
|item.amulet.magical_breathing|AmuletMagicalBreathing|U|표본 미발견|외형|P/x · world, items|magical_breathing, 효과 magical_breathing, AC 보너스 0|
|item.amulet.poison_resistance|AmuletPoisonResistance|U|표본 미발견|외형|P/x · world, items|poison_resistance, 효과 poison, AC 보너스 0|
|item.amulet.unchanging|AmuletUnchanging|U|표본 미발견|외형|P/x · world, items|unchanging, 효과 unchanging, AC 보너스 0|
|item.weapon.silver_saber|SilverSaber|R|소원 목록|고정|w/t · combat, projectiles|피해 1d8|
|item.weapon.two_handed_sword|TwoHandedSword|U|표본 미발견|고정|w/t · combat, projectiles|피해 1d12|
|item.weapon.war_hammer|WarHammer|U|표본 미발견|고정|w/t · combat, projectiles|피해 1d6|
|item.weapon.elven_dagger|ElvenDagger|G|kit Ranger|고정|w/t · combat, projectiles|피해 1d5|
|item.weapon.spear|Spear|G|Quest 3, kit Ranger|고정|w/t · combat, projectiles|피해 1d6|
|item.armor.silver_dragon_scale|ArmorSilverDragonScale|R|소원 목록|고정|e/x · items, combat|효과 reflection, AC 보너스 9|
|item.armor.gray_dragon_scale|ArmorGrayDragonScale|R|소원 목록|고정|e/x · items, combat|효과 magic_resistance, AC 보너스 9|
|item.armor.shield_reflection|ArmorShieldReflection|U|표본 미발견|고정|e/x · items, combat|효과 reflection, AC 보너스 2|
|item.armor.cloak_magic_resistance|ArmorCloakMagicResistance|U|표본 미발견|고정|e/x · items, combat|효과 magic_resistance, AC 보너스 1|
|item.armor.speed_boots|ArmorSpeedBoots|R|소원 목록|고정|e/x · items, combat|AC 보너스 1|
|item.potion.full_healing|PotionFullHealing|G|Planes 1, Planes 2, Planes 3, Planes 4|외형|q/v · items, dip|heal_4d8_plus_16|
|item.potion.gain_level|PotionGainLevel|U|표본 미발견|외형|q/v · items, dip|gain_level|
|item.potion.polymorph|PotionPolymorph|U|표본 미발견|외형|q/v · items, dip|polymorph_self|
|item.scroll.magic_mapping|ScrollMagicMapping|U|표본 미발견|외형|r · items|magic_mapping|
|item.food.lembas_wafer|FoodLembasWafer|G|kit Archeologist, kit Barbarian, kit Mage, kit Ranger 외 1곳|고정|f/t · items, pets|영양 800|
|item.gem.diamond|GemDiamond|G|Quest 3|고정|$/O · shop, altar|기본가 4000|
|item.gem.ruby|GemRuby|G|Quest 3|고정|$/O · shop, altar|기본가 3500|
