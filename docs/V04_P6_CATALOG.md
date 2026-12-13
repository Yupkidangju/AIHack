# V04-P6 공급원 대장

2026-12-13 KST · [진행 결과](V04_P6_PROGRESS.md) · [생성 검사](../tests/v04_p6_catalog.rs) · [P5 아이템](V04_P5_ITEMS.md)

## 몬스터 95종

[정의](../crates/aihack-content/src/data/monsters.toml)와 [열거형](../crates/aihack-core/src/domain/monster.rs)을 ID로 대조했다. 표는 한 종마다 대표 진입 경로 하나를 분류한다. G와 W에는 [초기 배치](../crates/aihack-runtime/src/bootstrap.rs) 외에도 추격·소환·변이가 있을 수 있다. G는 13직업 × seed 42·7·1234·0의 52개 생성 직후 살아 있는 개체가 있었던 층의 합집합이다. 같은 한 게임에 모두 있다는 의미가 아니다.

|구분|종수|근거|
|---|---:|---|
|G|45|고정·가중·펫·상점 NPC 등 실제 생성 확인. 대면·처치 여부와 분리|
|W|26|표본에 없었으나 Main 2~5의 [가중 후보](../crates/aihack-content/src/lib.rs)에 있음. 후보 층을 표시|
|P|20|6층 가중 후보. Main 6은 고정 배치이므로 일반 생성으로 세지 않음. [변이 완드](../crates/aihack-runtime/src/systems/projectiles.rs)가 현 층 깊이로 후보를 조회하는 경로이며 종별 변이 성공은 미확인|
|E|3|[펫 진화](../crates/aihack-runtime/src/systems/pets.rs)로 생성 가능한 형태|
|U|1|DemiLich는 깊이 8~20. 최대 지역 깊이는 Main 6이고 별도 고정 배치나 변이 후보를 찾지 못함|

행동 열은 AI 종류, 속도, 패시브 순이다. 원본의 [템플릿 변환](../crates/aihack-content/src/lib.rs), [이동·공격 및 행동 에너지](../crates/aihack-runtime/src/systems/monster_ai.rs), [전투](../crates/aihack-runtime/src/systems/combat.rs), [사망·시체](../crates/aihack-runtime/src/systems/death.rs)를 대조한다. 특수 진영은 [펫](../crates/aihack-runtime/src/systems/pets.rs) 및 [NPC](../crates/aihack-runtime/src/systems/npc.rs) 규칙도 따른다. 패시브 없음은 —로 표시한다.

|등록 ID|종|구분|층 또는 진입원|행동|
|---|---|---|---|---|
|monster.jackal|Jackal|G|Main1, Main2|wander · 12 · —|
|monster.goblin|Goblin|G|Main3|chase_on_sight · 12 · —|
|monster.floating_eye|FloatingEye|G|Main4, Mines1|stationary · 0 · paralyze_on_melee|
|monster.kobold|Kobold|G|Main2, Mines1, Mines2, Sokoban1, Sokoban2|chase_on_sight · 12 · —|
|monster.orc|Orc|G|Main4, Main5, Mines2, Quest1, Sokoban3, Sokoban4|chase_on_sight · 12 · —|
|monster.ogre|Ogre|G|Gehennom2, Main6, Quest1, Quest3|chase_on_sight · 10 · —|
|monster.giant_spider|GiantSpider|G|Mines1, Sokoban3, Sokoban4|chase_on_sight · 12 · poison_on_melee|
|monster.gnoll_archer|GnollArcher|G|Main4|ranged_on_sight · 12 · —|
|monster.troll|Troll|G|Gehennom1, Main5, Quest2|chase_on_sight · 10 · regenerate_hp|
|monster.fire_ant|FireAnt|G|Gehennom1, Main5, Main6, Quest2|chase_on_sight · 12 · fire_on_melee|
|monster.minotaur|Minotaur|G|Mines2|chase_on_sight · 12 · —|
|monster.dragon|Dragon|G|Gehennom4, Main6|ranged_on_sight · 10 · fire_breath|
|monster.bat|Bat|G|Mines1|wander · 24 · —|
|monster.kitten|Kitten|G|Main1|chase_on_sight · 18 · —|
|monster.housecat|Housecat|E|Kitten|chase_on_sight · 18 · —|
|monster.little_dog|LittleDog|G|Main1|chase_on_sight · 18 · —|
|monster.dog|Dog|E|LittleDog|chase_on_sight · 16 · —|
|monster.pony|Pony|G|Main1|chase_on_sight · 16 · —|
|monster.warhorse|Warhorse|E|Pony|chase_on_sight · 18 · —|
|monster.shopkeeper|Shopkeeper|G|Main2, Mines1|chase_on_sight · 18 · —|
|monster.temple_priest|TemplePriest|G|Main3|chase_on_sight · 12 · —|
|monster.oracle|Oracle|G|Main4|stationary · 0 · —|
|monster.watchman|Watchman|G|Mines1|chase_on_sight · 12 · —|
|monster.leprechaun|Leprechaun|W|Main 2,3,4,5|chase_on_sight · 15 · steal_gold|
|monster.nymph|Nymph|W|Main 3,4,5|chase_on_sight · 12 · steal_item|
|monster.rust_monster|RustMonster|W|Main 3,4,5|chase_on_sight · 18 · rust_metal|
|monster.black_pudding|BlackPudding|G|Main5|chase_on_sight · 6 · split_on_hit|
|monster.dwarf|Dwarf|W|Main 2,3,4,5|chase_on_sight · 12 · —|
|monster.medusa|Medusa|G|Main6|ranged_on_sight · 12 · gaze_paralyze|
|monster.orc_captain|OrcCaptain|W|Main 4,5|chase_on_sight · 12 · summon_allies|
|monster.grid_bug|GridBug|W|Main 2,3|wander · 12 · —|
|monster.newt|Newt|W|Main 2,3|wander · 6 · —|
|monster.gecko|Gecko|W|Main 2,3,4|wander · 6 · —|
|monster.lizard|Lizard|G|Main4|wander · 6 · —|
|monster.sewer_rat|SewerRat|G|Main4|wander · 12 · —|
|monster.giant_rat|GiantRat|W|Main 2,3,4,5|chase_on_sight · 10 · —|
|monster.cave_spider|CaveSpider|W|Main 2,3,4,5|chase_on_sight · 12 · —|
|monster.centipede|Centipede|G|Main2|chase_on_sight · 6 · poison_on_melee|
|monster.giant_beetle|GiantBeetle|W|Main 3,4,5|chase_on_sight · 6 · —|
|monster.killer_bee|KillerBee|W|Main 3,4,5|chase_on_sight · 18 · poison_on_melee|
|monster.queen_bee|QueenBee|P|Main 6 변이|chase_on_sight · 24 · poison_on_melee|
|monster.giant_bat|GiantBat|G|Main3|wander · 22 · —|
|monster.vampire_bat|VampireBat|W|Main 4,5|chase_on_sight · 20 · —|
|monster.fox|Fox|G|Main4|chase_on_sight · 15 · —|
|monster.wolf|Wolf|W|Main 3,4,5|chase_on_sight · 12 · —|
|monster.gnome|Gnome|G|Main2, Main5|chase_on_sight · 6 · —|
|monster.gnome_lord|GnomeLord|W|Main 3,4,5|chase_on_sight · 8 · —|
|monster.hobgoblin|Hobgoblin|W|Main 2,3,4,5|chase_on_sight · 10 · —|
|monster.bugbear|Bugbear|W|Main 4,5|chase_on_sight · 9 · —|
|monster.hill_giant|HillGiant|P|Main 6 변이|chase_on_sight · 10 · —|
|monster.stone_giant|StoneGiant|P|Main 6 변이|ranged_on_sight · 10 · —|
|monster.frost_giant|FrostGiant|P|Main 6 변이|ranged_on_sight · 12 · —|
|monster.fire_giant|FireGiant|P|Main 6 변이|ranged_on_sight · 12 · —|
|monster.ettin|Ettin|P|Main 6 변이|chase_on_sight · 12 · —|
|monster.centaur|Centaur|G|Main5|ranged_on_sight · 18 · —|
|monster.gargoyle|Gargoyle|P|Main 6 변이|chase_on_sight · 10 · —|
|monster.ice_troll|TrollIce|P|Main 6 변이|chase_on_sight · 10 · regenerate_hp|
|monster.rock_troll|TrollRock|P|Main 6 변이|chase_on_sight · 12 · regenerate_hp|
|monster.zombie|Zombie|W|Main 2,3,4,5|chase_on_sight · 6 · —|
|monster.ghoul|Ghoul|G|Main4|chase_on_sight · 6 · paralyze_on_melee|
|monster.mummy|Mummy|G|Main5|chase_on_sight · 9 · —|
|monster.wight|Wight|P|Main 6 변이|chase_on_sight · 12 · drain_life|
|monster.wraith|Wraith|G|Gehennom3|chase_on_sight · 12 · drain_life|
|monster.vampire|Vampire|P|Main 6 변이|chase_on_sight · 12 · drain_life|
|monster.vampire_lord|VampireLord|P|Main 6 변이|chase_on_sight · 14 · drain_life|
|monster.lich|Lich|P|Main 6 변이|ranged_on_sight · 12 · cold_breath|
|monster.demilich|DemiLich|U|미발견|ranged_on_sight · 12 · cold_breath|
|monster.skeleton|Skeleton|W|Main 3,4,5|chase_on_sight · 8 · —|
|monster.barrow_wight|BarrowWight|P|Main 6 변이|chase_on_sight · 10 · drain_life|
|monster.blue_jelly|BlueJelly|G|Main3|stationary · 0 · —|
|monster.spotted_jelly|SpottedJelly|W|Main 2,3,4,5|stationary · 0 · —|
|monster.ochre_jelly|OchreJelly|W|Main 4,5|chase_on_sight · 6 · —|
|monster.gelatinous_cube|GelatinousCube|W|Main 4,5|chase_on_sight · 6 · paralyze_on_melee|
|monster.gray_ooze|GrayOoze|G|Main3|chase_on_sight · 3 · rust_metal|
|monster.brown_mold|BrownMold|W|Main 2,3,4,5|stationary · 0 · —|
|monster.red_mold|RedMold|W|Main 2,3,4,5|stationary · 0 · —|
|monster.homunculus|Homunculus|W|Main 2,3,4,5|chase_on_sight · 12 · sleep_on_melee|
|monster.imp|Imp|W|Main 3,4,5|chase_on_sight · 12 · regenerate_hp|
|monster.mind_flayer|MindFlayer|P|Main 6 변이|ranged_on_sight · 12 · —|
|monster.fire_vortex|FireVortex|P|Main 6 변이|chase_on_sight · 20 · fire_on_melee|
|monster.ice_vortex|IceVortex|P|Main 6 변이|chase_on_sight · 20 · cold_breath|
|monster.white_dragon|WhiteDragon|P|Main 6 변이|ranged_on_sight · 12 · cold_breath|
|monster.blue_dragon|BlueDragon|P|Main 6 변이|ranged_on_sight · 12 · lightning_breath|
|monster.silver_dragon|SilverDragon|P|Main 6 변이|ranged_on_sight · 12 · cold_breath|
|monster.air_elemental|AirElemental|G|Planes2|chase_on_sight · 24 · —|
|monster.wizard_of_yendor|WizardOfYendor|G|Gehennom3|ranged_on_sight · 14 · summon_allies|
|monster.high_priest_moloch|HighPriestMoloch|G|Gehennom4|chase_on_sight · 13 · drain_life|
|monster.orcus|Orcus|G|Gehennom2|ranged_on_sight · 13 · cold_breath|
|monster.quest_nemesis|QuestNemesis|G|Quest3|ranged_on_sight · 13 · fire_breath|
|monster.earth_elemental|EarthElemental|G|Planes1|chase_on_sight · 10 · —|
|monster.fire_elemental|FireElemental|G|Planes3|chase_on_sight · 13 · fire_on_melee|
|monster.water_elemental|WaterElemental|G|Planes4|chase_on_sight · 12 · —|
|monster.rider_death|RiderDeath|G|Planes5|chase_on_sight · 14 · drain_life|
|monster.rider_pestilence|RiderPestilence|G|Planes5|chase_on_sight · 13 · poison_on_melee|
|monster.rider_famine|RiderFamine|G|Planes5|chase_on_sight · 13 · sleep_on_melee|

## 주문 28종

[7학파](../crates/aihack-core/src/campaign.rs)의 선천 주문과 마법서를 통한 학습을 구분한다. 전 종이 52개 생성 표본 전체에서 Sokoban 1~3, Quest 1~3, Gehennom 1~4, Planes 1~3의 각 층에 적어도 한 번 배치됐다. 이 13개 층을 아래에서 공통으로 표시한다. 한 게임에서 이들 층에 두 권씩만 공급되며 일부는 다른 층에서도 나왔다. 주문별 마법서 필드는 런타임 spellbook_spell에서 얻었다. [읽기·기억·실패율과 시전](../crates/aihack-runtime/src/systems/spells.rs)을 거치며 직업·MP·방향·저항·표적에 따라 결과가 다르다. MP는 기본 소모량이다. [대표 효과 검사](../tests/stage6_p12.rs)는 통제 표본이다.

|주문|학파|MP|방향|선천 직업|마법서|효과 경로|
|---|---|---:|---|---|---|---|
|ForceBolt|Attack|4|필요|Mage, Wizard|공통|힘 투사체 명중·피해|
|MagicMissile|Attack|6|필요|—|공통 + Main1|마법 투사체 명중·피해|
|Fireball|Attack|12|필요|—|공통|화염 범위·저항|
|ConeOfCold|Attack|12|필요|—|공통|냉기 범위·저항|
|LightningBolt|Attack|14|필요|—|공통|번개 피해·전기 저항|
|FingerOfDeath|Attack|20|필요|—|공통|언데드·마법 저항 검사 후 사망|
|Heal|Healing|5|—|Knight, Cleric, Valkyrie, Priest, Monk|공통|회복·해독|
|ExtraHealing|Healing|9|—|—|공통|추가 회복|
|CureSickness|Healing|8|—|—|공통|질환 해제|
|StoneToFlesh|Healing|9|필요|—|공통|변환 공격 피해|
|Detect|Divination|3|—|Scout, Mage, Cleric, Wizard, Rogue, Priest, Samurai, Ranger, Monk, Archeologist|공통|층의 적대 개체 수|
|IdentifySpell|Divination|8|—|—|공통|소지품 감정|
|MagicMapping|Divination|14|—|—|공통|지형 공개|
|DetectTreasure|Divination|10|—|—|공통|층의 바닥 물품 수|
|SleepSpell|Enchantment|5|필요|—|공통|수면 저항·에너지 -36|
|ConfuseMonster|Enchantment|6|필요|—|공통|에너지 감소|
|CharmMonster|Enchantment|9|필요|—|공통|가능한 표적을 펫으로 전환|
|SlowMonster|Enchantment|6|필요|—|공통|속도 절반·하한 3|
|RemoveCurseSpell|Clerical|9|—|—|공통 + Main3|장착품 저주 해제|
|Protection|Clerical|5|—|—|공통|HP·행운|
|TurnUndead|Clerical|11|—|—|공통|주변 언데드 피해|
|CreateFamiliar|Clerical|15|—|—|공통|인접 펫 소환|
|Jumping|Escape|4|필요|—|공통|최대 두 칸 이동|
|HasteSelf|Escape|9|—|—|공통|가속 타이머|
|TeleportAway|Escape|14|필요|—|공통|표적 위치 전환|
|Knock|Matter|4|필요|—|공통|문 열기|
|WizardLock|Matter|6|필요|—|공통|문 잠금|
|DigSpell|Matter|14|필요|—|공통|내부 벽 굴착·층 제한|

## P5 미확인 24종 재검토

BroadSword는 [제단 보상](../crates/aihack-runtime/src/systems/altar.rs)과 [고유품 생성](../crates/aihack-runtime/src/systems/artifacts.rs)을 통해 Sunsword로 얻었다. 비고유 일반품 출현은 확인하지 못했다. P5 원장의 U는 조사 당시 분류로 유지한다. 아래 23종은 초기 배치, 시작 장비, 상점, 퇴치, 제단·고유품, [침지](../crates/aihack-runtime/src/systems/dip.rs), [공개 소원 선택지](../crates/aihack-runtime/src/systems/projectiles.rs) 대조에서 캠페인 자연 획득을 입증하지 못했다. 직접 WishChoice 주입은 제외했다. [감사 50](audit/audit_report_50.md)의 A50-CAT-01로 이 23종과 DemiLich를 별도 HOLD로 추적한다. 공급이 불가능하다고 단정하지 않으며 시드 산술 시정과 분리한다.

|종류|경계|
|---|---|
|ScrollLevelTeleport|Legacy Main 1 배치만 확인|
|PotionBlindness|공개 공급원 미확인|
|PotionConfusion|공개 공급원 미확인|
|PotionHallucination|속도와 혼란 물약 조합. 혼란 물약 공급 미확인|
|PotionLevitation|공개 공급원 미확인|
|RingColdResistance|공개 공급원 미확인|
|RingShockResistance|공개 공급원 미확인|
|RingSleepResistance|공개 공급원 미확인|
|RingInvisibility|공개 공급원 미확인|
|RingLevitation|공개 공급원 미확인|
|RingConflict|공개 공급원 미확인|
|RingTeleportControl|공개 공급원 미확인|
|RingSeeInvisible|공개 공급원 미확인|
|AmuletMagicalBreathing|공개 공급원 미확인|
|AmuletPoisonResistance|공개 공급원 미확인|
|AmuletUnchanging|공개 공급원 미확인|
|TwoHandedSword|공개 공급원 미확인|
|WarHammer|공개 공급원 미확인|
|ArmorShieldReflection|공개 공급원 미확인|
|ArmorCloakMagicResistance|공개 공급원 미확인|
|PotionGainLevel|기존 성장 F 회귀가 지급한 물약. N 성장은 전투 XP로 달성|
|PotionPolymorph|공개 공급원 미확인|
|ScrollMagicMapping|공개 공급원 미확인|
