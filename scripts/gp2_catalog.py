"""GP-2 공개 후보 로그와 정의 원본을 대조하고 CSV를 출력한다 (Python 3.11+)."""

import argparse
import csv
import io
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LEDGER = ROOT / "docs/gameplay/GP-2_items.csv"
ROUTES = {
    "Weapon": "items::wield / projectiles::throw_item / engrave::engrave",
    "Armor": "items::wear / take_off",
    "Rock": "projectiles::throw_item",
    "Potion": "items::quaff / dip::dip_with_result",
    "Scroll": "items::read_at / identify / dip::dip_with_result",
    "Food": "items::eat / projectiles::throw_item",
    "Corpse": "items::eat / projectiles::throw_item",
    "Wand": "projectiles::zap_wand",
    "Amulet": "items::put_on / take_off",
    "Ring": "items::put_on / remove_ring / take_off",
    "Spellbook": "items::read_at / spells::study_spellbook",
    "Tool": "tools::apply",
    "Quest": "altar::offer",
    "Gem": "shop::sell / altar::offer",
}


def route(kind, group, definition):
    if kind == "Saddle":
        return "shop::buy / ability::special (Ride)"
    if kind == "RuneBow":
        return "items::wield / gear::can_fire"
    if kind == "RuneArrow":
        return "gear::change / projectiles::launch"
    action = definition.get("tool_action")
    if action == "container":
        return "containers::container_put / container_take"
    result = ROUTES[group]
    if kind == "WandWishing":
        result += " / projectiles::wish_with_item"
    if kind == "WandFire" or action == "dig":
        result += " / engrave::engrave"
    return result


def ledger(log):
    source = ROOT / "crates/aihack-content/src/data/items.toml"
    definitions = tomllib.loads(source.read_text(encoding="utf-8"))["item"]
    definitions += tomllib.loads(source.with_name("items_gp11.toml").read_text(encoding="utf-8"))["item"]
    definitions += tomllib.loads(source.with_name("items_gp14.toml").read_text(encoding="utf-8"))["item"]
    by_id = {d["id"]: d for d in definitions}
    p5 = (ROOT / "docs/V04_P5_ITEMS.md").read_text(encoding="utf-8")
    kinds = {s.split("|")[1]: s.split("|")[2] for s in p5.splitlines() if s.startswith("|item.")}
    kinds.update({"item.weapon.rune_bow":"RuneBow", "item.weapon.rune_arrow":"RuneArrow"})
    kinds["item.tool.saddle"] = "Saddle"
    lines = log.read_text(encoding="utf-8-sig").splitlines()
    rows = [line.split("GP2|", 1)[1].split("|") for line in lines if "GP2|" in line]
    if not (len(rows) == len(definitions) == len(by_id) == 133
            and set(by_id) == set(kinds) == {row[0] for row in rows}):
        raise ValueError("정의·원장·실행 ID의 개수 또는 집합 불일치")

    out = io.StringIO()
    writer = csv.writer(out, lineterminator="\n")
    writer.writerow(["정의 ID", "내부 종류", "분류", "원본 이름", "종류 미발견 또는 고정",
                     "감정 후", "외형 풀", "묶음", "단위 무게", "기본 가격", "정의 슬롯",
                     "정의 효과", "초기 문자 후보 F", "감정 후 문자 후보 F", "대표 처리 함수"])
    for item, kind, group, stack, hidden, weight, first, initial, known, final in rows:
        raw = by_id[item]
        # 감사 60에서 원본 카탈로그 해시를 유지하며 구별한 유일한 표시명이다.
        display = "wand of magic missile" if kind == "WandMagicMissile" else raw["name"]
        if (kind != kinds[item] or int(weight) != raw["weight"]
                or stack != str(raw["stackable"]).lower()
                or ("unidentified_pool" in raw) != (hidden == "true")
                or (first != known) != (hidden == "true") or known != display):
            raise ValueError(f"등록값 또는 표시 불일치 {item}")
        fields = ("effect", "tool_action", "container_capacity", "charges", "nutrition",
                  "ac_bonus", "damage", "hit_bonus")
        effects = " ".join(f"{field}={raw[field]}" for field in fields if field in raw)
        writer.writerow([item, kind, group, raw["name"], first, known,
                         raw.get("unidentified_pool", ""), stack, weight, raw["base_price"],
                         raw.get("slot", ""), effects, initial, final, route(kind, group, raw)])
    result = out.getvalue()
    parsed = list(csv.reader(io.StringIO(result)))
    if len(parsed) != 134 or any(len(row) != 15 for row in parsed):
        raise ValueError("헤더와 133개 물품 행의 CSV 형식 불일치")
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("log", type=Path, help="gp2 catalog --nocapture 출력")
    parser.add_argument("--write", action="store_true", help="원장 갱신 (기본은 대조)")
    args = parser.parse_args()
    result = ledger(args.log)
    current = LEDGER.with_name("GP-14_items.csv")
    if args.write:
        current.write_text(result, encoding="utf-8", newline="")
    elif result != current.read_text(encoding="utf-8"):
        raise SystemExit("현재 실행 결과와 GP-14 원장 불일치")
    print("GP-14 catalog OK (133)")
