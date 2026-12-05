# 120개 상태 표 — 30감정 × 4강도

`id = 감정 × 4 + 강도`. 아래 값은 `cargo run --release --bin pet -- --table` 로 러스트 상태 표에서
그대로 뽑은 것이다. 눈·입 모양 이름과 귀(perk/soft/twitch/droop/flat)·꼬리(up/curl/wag/swish/droop/tuck)
이름은 `PetArt.java` 의 그리기 함수와 1:1 대응한다.

감정 30: 기쁨·설렘·사랑·감동·뿌듯함·고마움·응원·신남·장난·호기심·집중·평온·나른함·졸림·멍때림·
배고픔·부끄러움·놀람·당황·어리둥절·안도·위로·미안함·시무룩·삐짐·억울함·질투·경계·투덜거림·지침

강도 4: 살짝(옅고 조용함) · 조금(기본) · 많이(표정이 커지고 이펙트가 늘어남) · 아주(가장 짙고 활발함)

| id | 상태 | 색 | 눈 | 입 | 볼 | 이펙트 | 귀 | 꼬리 | 바운스 | 떨림 | 호흡Hz | 파동 |
|---:|---|---|---|---|---|---|---|---|---:|---:|---:|---:|
| 0 | 기쁨·살짝 | #FFCF62 | happy_arc 0.97 | open_smile 0.38 | blush | note ×2 | perk 18° | wag 0.34 | 0.20 | 0.01 | 1.50 | 0.30 |
| 1 | 기쁨·조금 | #FFC440 | happy_arc 1.08 | open_smile 0.50 | blush | note ×3 | perk 20° | wag 0.61 | 0.34 | 0.02 | 1.58 | 0.40 |
| 2 | 기쁨·많이 | #FFC84A | happy_arc 1.20 | open_smile 0.61 | blush | note ×4 | perk 22° | wag 0.88 | 0.47 | 0.02 | 1.66 | 0.50 |
| 3 | 기쁨·아주 | #FFCD54 | happy_arc 1.31 | open_smile 0.73 | blush | note ×5 | twitch 24° | wag 1.00 | 0.61 | 0.07 | 1.74 | 0.60 |
| 4 | 설렘·살짝 | #FF91BA | sparkle 1.06 | small_o 0.24 | blush | heart ×2 | twitch 21° | swish 0.38 | 0.16 | 0.02 | 1.79 | 0.45 |
| 5 | 설렘·조금 | #FF78AA | sparkle 1.18 | small_o 0.32 | blush | heart ×4 | twitch 23° | swish 0.69 | 0.26 | 0.03 | 1.88 | 0.55 |
| 6 | 설렘·많이 | #FF81B0 | sparkle 1.31 | small_o 0.40 | blush | heart ×5 | twitch 26° | swish 0.99 | 0.37 | 0.04 | 1.98 | 0.65 |
| 7 | 설렘·아주 | #FF8BB6 | sparkle 1.44 | small_o 0.48 | blush | heart ×7 | twitch 29° | swish 1.00 | 0.47 | 0.08 | 2.07 | 0.75 |
| 8 | 사랑·살짝 | #FF7A9B | heart 1.09 | cat 0.14 | blush | heart ×3 | soft 16° | curl 0.25 | 0.13 | 0.01 | 1.64 | 0.45 |
| 9 | 사랑·조금 | #FF5C84 | heart 1.22 | cat 0.19 | blush | heart ×5 | soft 18° | curl 0.45 | 0.21 | 0.02 | 1.73 | 0.55 |
| 10 | 사랑·많이 | #FF668C | heart 1.35 | cat 0.25 | blush | heart ×7 | soft 20° | curl 0.64 | 0.29 | 0.02 | 1.82 | 0.65 |
| 11 | 사랑·아주 | #FF7194 | heart 1.47 | cat 0.30 | blush | heart ×8 | soft 22° | curl 0.84 | 0.38 | 0.07 | 1.91 | 0.75 |
| 12 | 감동·살짝 | #FFB0A7 | tear 1.01 | wavy 0.13 | tear | drop ×1 | droop 13° | curl 0.11 | 0.04 | 0.01 | 0.66 | 0.40 |
| 13 | 감동·조금 | #FF9E94 | tear 1.13 | wavy 0.18 | tear | drop ×2 | droop 14° | curl 0.20 | 0.08 | 0.01 | 0.69 | 0.50 |
| 14 | 감동·많이 | #FFA49A | tear 1.25 | wavy 0.23 | tear | drop ×3 | droop 16° | curl 0.29 | 0.10 | 0.01 | 0.73 | 0.60 |
| 15 | 감동·아주 | #FFABA0 | tear 1.38 | wavy 0.28 | tear | drop ×3 | flat 14° | curl 0.38 | 0.14 | 0.05 | 0.76 | 0.70 |
| 16 | 뿌듯함·살짝 | #F6D576 | crescent 0.94 | grin 0.28 | blush | sparkle ×2 | perk 24° | up 0.20 | 0.14 | 0.01 | 1.22 | 0.35 |
| 17 | 뿌듯함·조금 | #F4CC58 | crescent 1.05 | grin 0.37 | blush | sparkle ×4 | perk 27° | up 0.36 | 0.23 | 0.01 | 1.29 | 0.45 |
| 18 | 뿌듯함·많이 | #F5CF61 | crescent 1.16 | grin 0.46 | blush | sparkle ×5 | perk 30° | up 0.53 | 0.31 | 0.01 | 1.35 | 0.55 |
| 19 | 뿌듯함·아주 | #F6D36B | crescent 1.27 | grin 0.54 | blush | sparkle ×7 | twitch 33° | up 0.69 | 0.41 | 0.05 | 1.42 | 0.65 |
| 20 | 고마움·살짝 | #FFC08E | happy_arc 0.92 | smile 0.15 | blush | heart ×2 | soft 19° | wag 0.27 | 0.10 | 0.01 | 1.13 | 0.30 |
| 21 | 고마움·조금 | #FFB276 | happy_arc 1.03 | smile 0.21 | blush | heart ×3 | soft 22° | wag 0.49 | 0.16 | 0.01 | 1.19 | 0.40 |
| 22 | 고마움·많이 | #FFB77D | happy_arc 1.14 | smile 0.27 | blush | heart ×4 | soft 24° | wag 0.70 | 0.23 | 0.01 | 1.25 | 0.50 |
| 23 | 고마움·아주 | #FFBC84 | happy_arc 1.25 | smile 0.33 | blush | heart ×5 | soft 26° | wag 0.92 | 0.30 | 0.05 | 1.31 | 0.60 |
| 24 | 응원·살짝 | #FFA858 | star 1.10 | open_smile 0.42 | blush | sparkle ×2 | perk 26° | up 0.31 | 0.26 | 0.02 | 1.74 | 0.40 |
| 25 | 응원·조금 | #FF9434 | star 1.24 | open_smile 0.54 | blush | sparkle ×4 | perk 29° | up 0.57 | 0.44 | 0.03 | 1.83 | 0.50 |
| 26 | 응원·많이 | #FF9B3F | star 1.37 | open_smile 0.66 | blush | sparkle ×5 | perk 32° | up 0.82 | 0.61 | 0.04 | 1.92 | 0.60 |
| 27 | 응원·아주 | #FFA34B | star 1.50 | open_smile 0.79 | blush | sparkle ×7 | twitch 35° | up 1.00 | 0.78 | 0.08 | 2.02 | 0.70 |
| 28 | 신남·살짝 | #CAE469 | wide 1.24 | grin 0.45 | blush | note ×3 | twitch 27° | wag 0.45 | 0.36 | 0.04 | 1.97 | 0.55 |
| 29 | 신남·조금 | #BEDE48 | wide 1.39 | grin 0.59 | blush | note ×5 | twitch 31° | wag 0.81 | 0.60 | 0.05 | 2.08 | 0.65 |
| 30 | 신남·많이 | #C4E154 | wide 1.54 | grin 0.72 | blush | note ×7 | twitch 34° | wag 1.00 | 0.84 | 0.07 | 2.18 | 0.75 |
| 31 | 신남·아주 | #CAE461 | wide 1.69 | grin 0.85 | blush | note ×8 | twitch 37° | wag 1.00 | 1.00 | 0.13 | 2.29 | 0.85 |
| 32 | 장난·살짝 | #87DD96 | wink 0.92 | tongue 0.35 | none | note ×2 | twitch 22° | swish 0.40 | 0.27 | 0.04 | 1.46 | 0.25 |
| 33 | 장난·조금 | #6CD680 | wink 1.03 | tongue 0.46 | none | note ×3 | twitch 25° | swish 0.73 | 0.45 | 0.05 | 1.53 | 0.35 |
| 34 | 장난·많이 | #76DA86 | wink 1.14 | tongue 0.56 | none | note ×4 | twitch 28° | swish 1.00 | 0.63 | 0.07 | 1.61 | 0.45 |
| 35 | 장난·아주 | #81DF8D | wink 1.25 | tongue 0.67 | none | note ×5 | twitch 31° | swish 1.00 | 0.81 | 0.13 | 1.69 | 0.55 |
| 36 | 호기심·살짝 | #73C5FC | round 1.18 | small_o 0.31 | none | question ×1 | perk 24° | up 0.18 | 0.08 | 0.00 | 0.99 | 0.20 |
| 37 | 호기심·조금 | #54B8FC | round 1.32 | small_o 0.41 | none | question ×1 | perk 27° | up 0.32 | 0.14 | 0.00 | 1.04 | 0.30 |
| 38 | 호기심·많이 | #60BDFC | round 1.46 | small_o 0.51 | none | question ×1 | perk 30° | up 0.47 | 0.19 | 0.00 | 1.09 | 0.40 |
| 39 | 호기심·아주 | #6DC3FC | round 1.60 | small_o 0.60 | none | question ×2 | twitch 33° | up 0.61 | 0.24 | 0.04 | 1.14 | 0.50 |
| 40 | 집중·살짝 | #77A0E9 | squint 0.85 | flat 0.04 | none | sparkle ×1 | perk 11° | up 0.04 | 0.01 | 0.01 | 0.85 | 0.12 |
| 41 | 집중·조금 | #588AE4 | squint 0.95 | flat 0.07 | none | sparkle ×1 | perk 13° | up 0.08 | 0.02 | 0.02 | 0.89 | 0.22 |
| 42 | 집중·많이 | #6191E6 | squint 1.05 | flat 0.10 | none | sparkle ×1 | perk 14° | up 0.12 | 0.03 | 0.02 | 0.94 | 0.32 |
| 43 | 집중·아주 | #6B98E9 | squint 1.15 | flat 0.13 | none | sparkle ×2 | twitch 15° | up 0.15 | 0.04 | 0.07 | 0.98 | 0.42 |
| 44 | 평온·살짝 | #97D0BA | crescent 0.87 | cat 0.08 | none | none ×0 | soft 18° | curl 0.09 | 0.03 | 0.00 | 0.42 | 0.25 |
| 45 | 평온·조금 | #80C6AC | crescent 0.98 | cat 0.12 | none | none ×0 | soft 20° | curl 0.16 | 0.04 | 0.00 | 0.45 | 0.35 |
| 46 | 평온·많이 | #89CBB2 | crescent 1.08 | cat 0.16 | none | none ×0 | soft 22° | curl 0.23 | 0.06 | 0.00 | 0.47 | 0.45 |
| 47 | 평온·아주 | #92D0B8 | crescent 1.19 | cat 0.21 | none | none ×0 | soft 24° | curl 0.31 | 0.08 | 0.04 | 0.49 | 0.55 |
| 48 | 나른함·살짝 | #A6CFC6 | half 0.81 | wavy 0.07 | none | dots ×1 | droop 14° | droop 0.05 | 0.02 | 0.00 | 0.33 | 0.18 |
| 49 | 나른함·조금 | #92C4BA | half 0.91 | wavy 0.11 | none | dots ×2 | droop 16° | droop 0.09 | 0.03 | 0.00 | 0.35 | 0.28 |
| 50 | 나른함·많이 | #99C8BE | half 1.00 | wavy 0.14 | none | dots ×3 | droop 18° | droop 0.12 | 0.04 | 0.00 | 0.36 | 0.38 |
| 51 | 나른함·아주 | #A0CCC2 | half 1.10 | wavy 0.18 | none | dots ×3 | flat 16° | droop 0.16 | 0.05 | 0.04 | 0.38 | 0.48 |
| 52 | 졸림·살짝 | #A9A8DB | half 0.75 | yawn 0.21 | shadow | zzz ×1 | droop 11° | tuck 0.03 | 0.01 | 0.00 | 0.26 | 0.15 |
| 53 | 졸림·조금 | #9696D2 | half 0.84 | yawn 0.28 | shadow | zzz ×2 | droop 13° | tuck 0.06 | 0.02 | 0.00 | 0.28 | 0.25 |
| 54 | 졸림·많이 | #9D9DD6 | half 0.93 | yawn 0.35 | shadow | zzz ×3 | droop 14° | tuck 0.08 | 0.03 | 0.00 | 0.29 | 0.35 |
| 55 | 졸림·아주 | #A5A4DB | half 1.02 | yawn 0.42 | shadow | zzz ×3 | flat 12° | tuck 0.11 | 0.04 | 0.04 | 0.31 | 0.45 |
| 56 | 멍때림·살짝 | #BBC5D4 | dot 0.83 | flat 0.03 | none | dots ×2 | soft 10° | droop 0.02 | 0.01 | 0.00 | 0.47 | 0.10 |
| 57 | 멍때림·조금 | #ACB8CA | dot 0.93 | flat 0.05 | none | dots ×3 | soft 11° | droop 0.03 | 0.01 | 0.00 | 0.50 | 0.20 |
| 58 | 멍때림·많이 | #B2BDCE | dot 1.03 | flat 0.08 | none | dots ×4 | soft 12° | droop 0.04 | 0.02 | 0.00 | 0.52 | 0.30 |
| 59 | 멍때림·아주 | #B8C3D3 | dot 1.12 | flat 0.11 | none | dots ×5 | soft 13° | droop 0.05 | 0.03 | 0.04 | 0.55 | 0.40 |
| 60 | 배고픔·살짝 | #EBB781 | sparkle 1.09 | munch 0.29 | blush | food ×2 | perk 21° | swish 0.22 | 0.10 | 0.01 | 1.32 | 0.25 |
| 61 | 배고픔·조금 | #E8A868 | sparkle 1.22 | munch 0.39 | blush | food ×3 | perk 23° | swish 0.41 | 0.16 | 0.02 | 1.39 | 0.35 |
| 62 | 배고픔·많이 | #EAAD6E | sparkle 1.35 | munch 0.48 | blush | food ×4 | perk 26° | swish 0.59 | 0.23 | 0.02 | 1.46 | 0.45 |
| 63 | 배고픔·아주 | #EDB375 | sparkle 1.47 | munch 0.57 | blush | food ×5 | twitch 29° | swish 0.85 | 0.30 | 0.07 | 1.53 | 0.55 |
| 64 | 부끄러움·살짝 | #FFACC6 | closed 0.88 | wavy 0.10 | blush | sparkle ×1 | droop 16° | tuck 0.09 | 0.04 | 0.01 | 1.03 | 0.25 |
| 65 | 부끄러움·조금 | #FF9ABA | closed 0.99 | wavy 0.14 | blush | sparkle ×2 | droop 18° | tuck 0.17 | 0.08 | 0.02 | 1.09 | 0.35 |
| 66 | 부끄러움·많이 | #FFA0BE | closed 1.09 | wavy 0.19 | blush | sparkle ×3 | droop 20° | tuck 0.25 | 0.10 | 0.02 | 1.14 | 0.45 |
| 67 | 부끄러움·아주 | #FFA6C2 | closed 1.20 | wavy 0.23 | blush | sparkle ×3 | flat 18° | tuck 0.32 | 0.14 | 0.07 | 1.20 | 0.55 |
| 68 | 놀람·살짝 | #FFA95E | wide 1.33 | gasp 0.56 | sweat | exclaim ×1 | perk 30° | up 0.16 | 0.25 | 0.15 | 1.88 | 0.50 |
| 69 | 놀람·조금 | #FF963A | wide 1.49 | gasp 0.72 | sweat | exclaim ×2 | perk 34° | up 0.28 | 0.41 | 0.23 | 1.98 | 0.60 |
| 70 | 놀람·많이 | #FF9E46 | wide 1.65 | gasp 0.87 | sweat | exclaim ×3 | perk 38° | up 0.41 | 0.58 | 0.30 | 2.08 | 0.70 |
| 71 | 놀람·아주 | #FFA652 | wide 1.81 | gasp 1.00 | sweat | exclaim ×3 | twitch 42° | up 0.54 | 0.74 | 0.41 | 2.18 | 0.80 |
| 72 | 당황·살짝 | #FF9E95 | wide 1.20 | wavy 0.20 | sweat | exclaim ×1 | flat 8° | swish 0.27 | 0.09 | 0.21 | 1.60 | 0.40 |
| 73 | 당황·조금 | #FF887E | wide 1.34 | wavy 0.26 | sweat | exclaim ×1 | flat 9° | swish 0.49 | 0.15 | 0.31 | 1.68 | 0.50 |
| 74 | 당황·많이 | #FF8F85 | wide 1.48 | wavy 0.33 | sweat | exclaim ×1 | flat 10° | swish 0.70 | 0.21 | 0.42 | 1.77 | 0.60 |
| 75 | 당황·아주 | #FF968C | wide 1.62 | wavy 0.40 | sweat | exclaim ×2 | flat 9° | swish 0.92 | 0.27 | 0.56 | 1.85 | 0.70 |
| 76 | 어리둥절·살짝 | #C9BBEC | spiral 1.01 | small_o 0.24 | none | question ×1 | twitch 16° | swish 0.16 | 0.05 | 0.02 | 1.08 | 0.20 |
| 77 | 어리둥절·조금 | #BEAEE8 | spiral 1.13 | small_o 0.32 | none | question ×2 | twitch 18° | swish 0.28 | 0.09 | 0.03 | 1.14 | 0.30 |
| 78 | 어리둥절·많이 | #C2B2EA | spiral 1.25 | small_o 0.40 | none | question ×3 | twitch 20° | swish 0.41 | 0.13 | 0.04 | 1.20 | 0.40 |
| 79 | 어리둥절·아주 | #C6B7EC | spiral 1.38 | small_o 0.48 | none | question ×3 | twitch 22° | swish 0.85 | 0.16 | 0.08 | 1.25 | 0.50 |
| 80 | 안도·살짝 | #AEDDD0 | closed 0.92 | smile 0.17 | blush | sparkle ×1 | droop 14° | droop 0.05 | 0.04 | 0.00 | 0.52 | 0.30 |
| 81 | 안도·조금 | #9ED6C6 | closed 1.03 | smile 0.24 | blush | sparkle ×2 | droop 16° | droop 0.09 | 0.06 | 0.00 | 0.54 | 0.40 |
| 82 | 안도·많이 | #A3D9C9 | closed 1.14 | smile 0.30 | blush | sparkle ×3 | droop 18° | droop 0.12 | 0.08 | 0.00 | 0.57 | 0.50 |
| 83 | 안도·아주 | #A9DCCD | closed 1.25 | smile 0.36 | blush | sparkle ×3 | flat 16° | droop 0.16 | 0.11 | 0.04 | 0.60 | 0.60 |
| 84 | 위로·살짝 | #FFBE9A | closed 0.92 | smile 0.14 | blush | heart ×1 | droop 13° | curl 0.14 | 0.04 | 0.00 | 0.61 | 0.35 |
| 85 | 위로·조금 | #FFB084 | closed 1.03 | smile 0.19 | blush | heart ×2 | droop 14° | curl 0.24 | 0.08 | 0.00 | 0.64 | 0.45 |
| 86 | 위로·많이 | #FFB58C | closed 1.14 | smile 0.25 | blush | heart ×3 | droop 16° | curl 0.35 | 0.10 | 0.00 | 0.68 | 0.55 |
| 87 | 위로·아주 | #FFBB94 | closed 1.25 | smile 0.30 | blush | heart ×3 | flat 14° | curl 0.46 | 0.14 | 0.04 | 0.71 | 0.65 |
| 88 | 미안함·살짝 | #DDB7C0 | half 0.86 | wavy 0.11 | sweat | drop ×1 | droop 10° | tuck 0.06 | 0.02 | 0.01 | 0.80 | 0.20 |
| 89 | 미안함·조금 | #D6A8B2 | half 0.97 | wavy 0.16 | sweat | drop ×1 | droop 11° | tuck 0.11 | 0.04 | 0.02 | 0.84 | 0.30 |
| 90 | 미안함·많이 | #D9ADB7 | half 1.07 | wavy 0.21 | sweat | drop ×1 | droop 12° | tuck 0.16 | 0.05 | 0.02 | 0.88 | 0.40 |
| 91 | 미안함·아주 | #DDB3BC | half 1.17 | wavy 0.25 | sweat | drop ×2 | flat 11° | tuck 0.21 | 0.07 | 0.07 | 0.93 | 0.50 |
| 92 | 시무룩·살짝 | #A6B4CF | half 0.83 | frown 0.07 | shadow | cloud ×1 | droop 8° | droop 0.03 | 0.01 | 0.01 | 0.56 | 0.15 |
| 93 | 시무룩·조금 | #94A4C4 | half 0.93 | frown 0.11 | shadow | cloud ×1 | droop 9° | droop 0.06 | 0.02 | 0.02 | 0.59 | 0.25 |
| 94 | 시무룩·많이 | #9AAAC8 | half 1.03 | frown 0.14 | shadow | cloud ×1 | droop 10° | droop 0.08 | 0.03 | 0.02 | 0.62 | 0.35 |
| 95 | 시무룩·아주 | #A1B0CD | half 1.12 | frown 0.18 | shadow | cloud ×2 | flat 9° | droop 0.11 | 0.04 | 0.07 | 0.65 | 0.45 |
| 96 | 삐짐·살짝 | #ED848D | cross 0.92 | pout 0.21 | anger | anger ×1 | flat 10° | swish 0.38 | 0.05 | 0.11 | 1.27 | 0.20 |
| 97 | 삐짐·조금 | #E86874 | cross 1.03 | pout 0.28 | anger | anger ×2 | flat 11° | swish 0.69 | 0.09 | 0.16 | 1.34 | 0.30 |
| 98 | 삐짐·많이 | #EA727C | cross 1.14 | pout 0.35 | anger | anger ×3 | flat 12° | swish 0.99 | 0.13 | 0.22 | 1.40 | 0.40 |
| 99 | 삐짐·아주 | #ED7C85 | cross 1.25 | pout 0.42 | anger | anger ×3 | flat 11° | swish 1.00 | 0.16 | 0.31 | 1.47 | 0.50 |
| 100 | 억울함·살짝 | #D697C8 | tear 1.03 | wavy 0.17 | tear | drop ×2 | droop 6° | tuck 0.08 | 0.04 | 0.06 | 1.17 | 0.20 |
| 101 | 억울함·조금 | #CC80BC | tear 1.15 | wavy 0.23 | tear | drop ×3 | droop 7° | tuck 0.14 | 0.06 | 0.09 | 1.24 | 0.30 |
| 102 | 억울함·많이 | #D188C1 | tear 1.28 | wavy 0.29 | tear | drop ×4 | droop 8° | tuck 0.20 | 0.08 | 0.12 | 1.30 | 0.40 |
| 103 | 억울함·아주 | #D690C7 | tear 1.40 | wavy 0.35 | tear | drop ×5 | flat 7° | tuck 0.27 | 0.11 | 0.19 | 1.36 | 0.50 |
| 104 | 질투·살짝 | #8FC08E | squint 0.88 | pout 0.15 | anger | anger ×1 | flat 11° | swish 0.43 | 0.04 | 0.07 | 1.36 | 0.20 |
| 105 | 질투·조금 | #76B276 | squint 0.99 | pout 0.21 | anger | anger ×1 | flat 13° | swish 0.77 | 0.08 | 0.11 | 1.44 | 0.30 |
| 106 | 질투·많이 | #7EB87D | squint 1.09 | pout 0.27 | anger | anger ×1 | flat 14° | swish 1.00 | 0.10 | 0.14 | 1.51 | 0.40 |
| 107 | 질투·아주 | #87BE84 | squint 1.20 | pout 0.33 | anger | anger ×2 | flat 12° | swish 1.00 | 0.14 | 0.22 | 1.58 | 0.50 |
| 108 | 경계·살짝 | #8798B6 | squint 0.86 | flat 0.04 | sweat | cloud ×1 | perk 29° | up 0.09 | 0.04 | 0.07 | 1.03 | 0.18 |
| 109 | 경계·조금 | #6C80A4 | squint 0.97 | flat 0.07 | sweat | cloud ×1 | perk 32° | up 0.16 | 0.06 | 0.11 | 1.09 | 0.28 |
| 110 | 경계·많이 | #7589AB | squint 1.07 | flat 0.10 | sweat | cloud ×1 | perk 36° | up 0.23 | 0.08 | 0.14 | 1.14 | 0.38 |
| 111 | 경계·아주 | #7F92B2 | squint 1.17 | flat 0.13 | sweat | cloud ×2 | twitch 40° | up 0.31 | 0.11 | 0.22 | 1.20 | 0.48 |
| 112 | 투덜거림·살짝 | #C0AF9E | squint 0.83 | pout 0.13 | none | steam ×1 | flat 13° | swish 0.29 | 0.03 | 0.05 | 1.17 | 0.18 |
| 113 | 투덜거림·조금 | #B29E8A | squint 0.93 | pout 0.18 | none | steam ×2 | flat 14° | swish 0.53 | 0.04 | 0.07 | 1.24 | 0.28 |
| 114 | 투덜거림·많이 | #B7A490 | squint 1.03 | pout 0.23 | none | steam ×3 | flat 16° | swish 0.76 | 0.06 | 0.10 | 1.30 | 0.38 |
| 115 | 투덜거림·아주 | #BCAA96 | squint 1.12 | pout 0.28 | none | steam ×3 | flat 14° | swish 0.99 | 0.08 | 0.16 | 1.36 | 0.48 |
| 116 | 지침·살짝 | #A7A7B0 | half 0.77 | wavy 0.08 | sweat | steam ×1 | droop 5° | droop 0.02 | 0.01 | 0.03 | 0.38 | 0.12 |
| 117 | 지침·조금 | #94949E | half 0.87 | wavy 0.12 | sweat | steam ×1 | droop 5° | droop 0.03 | 0.01 | 0.05 | 0.40 | 0.22 |
| 118 | 지침·많이 | #9A9AA4 | half 0.96 | wavy 0.16 | sweat | steam ×1 | droop 6° | droop 0.04 | 0.02 | 0.06 | 0.42 | 0.32 |
| 119 | 지침·아주 | #A1A1AB | half 1.05 | wavy 0.21 | sweat | steam ×2 | flat 5° | droop 0.05 | 0.03 | 0.12 | 0.44 | 0.42 |
