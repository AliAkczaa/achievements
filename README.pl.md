<p align="center"><img src="docs/assets/banner.png" alt="GTA VI Achievements Enhanced — More than just achievements. — V3.1" width="100%"></p>
<p align="center"><a href="README.md">English</a></p>

# GTA VI Achievements Enhanced

**More than just achievements.**

Lokalny overlay do śledzenia osiągnięć w GTA VI. Obejmuje 55 osiągnięć, 249 statystyk i 18 dynamicznych liczników oraz rozszerzone statystyki Jasona i Lucii oraz checklistę ukończenia gry w 100%. Działa offline jako pojedynczy DLL Windows x64.

<p align="center"><img src="docs/assets/features.png" alt="Osiągnięcia, Extended Statistics i śledzenie 100%" width="100%"></p>

Podglądy pochodzą z natywnego renderera Windows. Pokazują syntetyczne przykłady, nie zrzuty z rozgrywki.

| Lista osiągnięć | Powiadomienie |
|---|---|
| ![Lista](docs/assets/previews/list.png) | ![Powiadomienie](docs/assets/previews/toast.png) |

[O projekcie po polsku](docs/assets/previews/about-pl.png)

## Funkcje

- **Osiągnięcia** — 55 wpisów, 1000G, odzyskiwanie i lokalny zapis postępu, powiadomienia, ukryte osiągnięcia i szczegóły.
- **Extended Statistics** — osiem kategorii dla profilu ogólnego oraz Jasona i Lucii. Obejmują finanse, walkę, podróże, aktywności, kolekcje, rekordy, rozwój postaci i Criminal Profile.
- **100% Completion** — 35 pozycji checklisty gry. Dane live, szacunki, brakujące i nieaktualne odczyty są rozróżniane.
- Interfejs dostępny w 12 językach oraz `auto`.

## Wydanie 3.1.0

Katalog obejmuje 249 statystyk i 18 dynamicznych liczników poziomu pościgu. Poprawiono prezentację zweryfikowanych danych oraz układ i przewijanie wszystkich ośmiu kategorii. Podglądy używają syntetycznych wartości.

## Instalacja i aktualizacja

1. Pobierz `achievements.dll` z [najnowszego wydania](https://github.com/AliAkczaa/gta-vi-achievements-enhanced/releases/latest).
2. Zamknij grę i zastąp stary DLL w katalogu `mods` loadera.
3. Pozostaw tylko jedną kopię moda.

Postęp i konfiguracja są przechowywane lokalnie w `%LOCALAPPDATA%\GTA VI Achievements Enhanced`. Pliki starego formatu mogą zostać przeniesione, gdy ich źródło jest jednoznaczne.

## Sterowanie

| Klawiatura | Działanie | Kontroler | Działanie |
|---|---|---|---|
| F4 | Otwórz / zamknij | `LB+RB+DPadDown` | Otwórz / zamknij |
| Backspace | Wróć / zamknij | B | Wróć |
| Enter | Wybierz | A | Wybierz |
| Tab / Shift+Tab | Zmień zakładkę | LB / RB | Zmień zakładkę |
| Strzałki | Nawiguj | D-pad | Nawiguj |

## Języki i konfiguracja

Dostępne języki: English, Polski, Русский, Українська, Deutsch, Français, Español, Italiano, Português do Brasil, Türkçe, 简体中文, 繁體中文 oraz `auto`. Ustawienia edytuje się w `config.ini` obok danych moda. Zmiany zaczynają działać po restarcie.

## Kompatybilność i prywatność

V3 jest kompilowany jako Windows x64 DLL. Istnieją wcześniejsze testy użytkowników dla LARP i Darner, lecz pełna zgodność bieżącego wydania nie została potwierdzona. Vodka i MiniXS mają zgłoszenia o działaniu wcześniejszych buildów. Pozostałe loadery są niezweryfikowane.

Odczyt statystyk i zapis postępu odbywa się lokalnie. Odczyt checklisty korzysta z pamięci gry tylko po otwarciu zakładki. Mod nie zapisuje do gry ani plików zapisów i nie łączy się z siecią.

## Kompilacja

Na Windows z narzędziami Visual Studio C++ i Rust uruchom:

```powershell
rustup target add x86_64-pc-windows-msvc
cargo test --locked --target x86_64-pc-windows-msvc
cargo build --locked --release --target x86_64-pc-windows-msvc
```

Każdy build wymaga 55 lokalnych grafik z `pack/achievement-icons/` i osadza je w DLL. Brak lub błąd grafiki przerywa kompilację.

## Credits

Projekt rozwija **MowMiAli** na bazie kodu Sumo1433/SumoNoir dostępnego na licencji MIT. Szczegółowe źródła, wkład i credits znajdują się w [CREDITS.md](CREDITS.md). Projekt jest nieoficjalny i nie jest powiązany z Rockstar Games, Take-Two Interactive ani Microsoft.
