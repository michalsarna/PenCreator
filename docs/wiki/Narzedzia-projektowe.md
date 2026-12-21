🌐 [English](Design-Tools) · **Polski** · [简体中文](Design-Tools-ZH) · [한국어](Design-Tools-KO)

# Narzędzia projektowe

PenCreator edytuje kształty tymi samymi narzędziami co LightCreator i MillCreator (baseCreator). Klawisze narzędzi są na stronie [Skróty klawiszowe](Skroty-klawiszowe), menu na stronie [Menu](Menu).

## Tekst

Wybierz **Tekst (T)** i kliknij na obszarze roboczym: miga tam kursor, a to, co piszesz, pojawia się od razu w tym miejscu; działają klawisze pola tekstowego (strzałki, Shift zaznacza, kopiowanie i wklejanie, Enter zaczyna nowy wiersz). Obok otwiera się karta **Właściwości** z czcionką, rozmiarem, pogrubieniem i kursywą, odstępami między literami i wierszami, łukiem i wyrównaniem; tam też można zmienić treść. Kliknięcie między literami przenosi kursor, a przeciągnięcie po nich je zaznacza. Po skasowaniu ostatniej litery kursor czeka na nowe; tekst bez liter znika, gdy wybierzesz inne narzędzie. *Esc* kończy pisanie, a podwójne kliknięcie tekstu narzędziem zaznaczania otwiera go ponownie. **Zamień na krzywe** robi z tekstu kształty, których węzły można edytować. Nowy tekst bierze ustawienia ostatnio zmienianego. Prawy przycisk na tekście daje **Podziel na linie**, **Podziel na wyrazy** i **Podziel na litery**: każda linia, wyraz lub litera staje się osobnym polem tekstowym w tym samym miejscu, z tą samą czcionką, warstwą i grupą (spacje i końce linii są pomijane; litery wygiętego tekstu idą po jego łuku).

## Edycja

* **Prawy przycisk myszy** na kształcie otwiera jego menu: **Kopiuj**, **Wklej**, **Powiel**, **Usuń**, **Zaznacz wszystko**, **Grupuj**, **Rozgrupuj**, **Zablokuj**, **Odblokuj**, odbicia i obroty o ćwierć, podmenu **Rozmieść** (kolejność, wyrównanie, wyśrodkowanie, **Edytuj węzły**, **Zamień na ścieżkę**) i podmenu **Operacje na kształtach** (**Suma**, **Część wspólna**, **Odejmij**, **Różnica symetryczna**, **Przesuń obrys…**, **Zaokrąglij rogi…**, **Zamień na krzywe**; są też w menu **Rozmieść**); dla obrazu także **Dostosuj obraz…** i **Wektoryzacja obrazu…**. Pozycje, które nie pasują do zaznaczenia, są szare.
* **Dwa razy Esc** (drugi Esc w ciągu pół sekundy) wraca do narzędzia **Zaznaczanie (V)**.
* **Rząd warstw** pod obszarem roboczym: po jednym kolorze na każdą z 64 warstw (kropka oznacza warstwy z kształtami); kliknięcie przenosi zaznaczone kształty na tę warstwę, dwuklik otwiera jej ustawienia. Zobacz [Warstwy i pisaki](Warstwy-i-pisaki).

## Import

* **DXF:** **Plik → Importuj → Importuj DXF…** (albo **Plik → Otwórz…**, albo przeciągnięcie pliku) wczytuje ASCII `.dxf` (R12 i nowsze): linie, polilinie z łukami, łuki, okręgi, elipsy, splajny i bloki jako kontury, w milimetrach (jednostka pliku jest odczytywana), łuki i okręgi jako krzywe; linie, które się stykają, stają się jedną ścieżką. Warstwy DXF trafiają na warstwy projektu, na których nie ma jeszcze kształtów, jedna po drugiej. To, co nie jest linią, jest pomijane i wymienione w pasku stanu. **Rozmieść → Połącz ścieżki automatycznie…** / **Zamknij ścieżkę z tolerancją…** naprawiają ścieżki, które nie są całkiem zamknięte, a **Plik → Eksportuj → Eksportuj zaznaczenie jako SVG…** / **Eksportuj zaznaczenie jako DXF…** zapisują kształty z powrotem.
* **LightBurn, MillMage i UGS Designer:** **Plik → Importuj → Importuj projekt LightBurn / MillMage…** (`.lbrn2`, `.lbrn`, `.mage`) i **Importuj projekt UGS…** (`.ugsd`) dodają kształty do rysunku. Sposoby cięcia projektu UGS ustawiają warstwy, na których nie ma jeszcze kształtów (kieszeń lub wypełnienie dostaje rysowanie **Wypełnienie liniami**, pozostałe **Kontur**).
* **Pliki innych programów, w obie strony:** DXF (obecny i R12, *legacy*), Illustrator (także stary w PostScripcie), SVG z obrazami oraz projekty LightBurna (`.lbrn2`, `.lbrn`) i MillMage'a (`.mage`) są wczytywane i tak samo zapisywane. **Plik → Eksportuj** zapisuje je z powrotem: **Eksportuj DXF…** (obecny rodzaj), **Eksportuj DXF R12 (starszy)…**, **Eksportuj Adobe Illustrator…**, **Eksportuj projekt LightBurn…** (`.lbrn2`, albo `.lbrn`, gdy tak nazwiesz plik) i **Eksportuj projekt MillMage…**, obok **Eksportuj SVG…**. Krzywe zostają (DXF spłaszcza je do 0,01 mm); obrazy trafiają do plików SVG, LightBurna i MillMage'a, a z DXF i Illustratora są pomijane (program mówi, ile).
* **Obrazy (bitmapy):** **Plik → Importuj → Import obrazu…** (albo upuszczenie pliku PNG, JPG, BMP, GIF lub WebP na okno) otwiera okno importu: obrót, odbicie, jasność, kontrast, gamma, automatyczne poziomy, negatyw i rozmiar. **Dostosuj obraz…** (w sekcji *Obraz* karty **Właściwości** albo **Rozmieść → Dostosuj obraz…**) zmienia obraz na stronie, a **Wektoryzacja obrazu…** (ta sama sekcja albo **Rozmieść → Wektoryzacja obrazu…**) zamienia jego ciemne (lub jasne) obszary na kontury (próg, filtr plamek, uproszczenie, wygładzanie krzywych), które są rysowane jak każdy inny kształt. **Rozmieść → Obrysuj w stylu…** rysuje obraz na nowo liniami w jednym z 21 stylów (wężyki, spirala, puentylizm, kreskowanie, linie przepływu, jedna ciągła linia…): zobacz [Obrysuj w stylu](Obrys-w-stylu).
* **Edytuj obraz…** (menu **Rozmieść**, menu prawego przycisku myszy albo pomarańczowy przycisk karty **Style obrazu**) otwiera edytor zdjęć zaznaczonego obrazu: **pędzel**, **gumkę** (maluje bielą), **klonowanie** (Ctrl+klik, na Macu Cmd+klik, w miejscu, z którego kopiować, potem malowanie) i **wypełnienie** obszaru podobnych szarości wokół kliknięcia, tylko w szarościach, z rozmiarem, twardością, kryciem i tolerancją, Cofnij i Ponów. Kółko powiększa, prawy lub środkowy przycisk przesuwa obraz; rysunek zmienia się dopiero po **Zastosuj**.
* **Zamień na obraz…** (zaznaczone kształty, bez obrazów) robi z nich jeden obraz: podgląd, rozdzielczość (DPI), rozmiar, wypełnienie zamkniętych kształtów i grubość linii. **Usuń potem obiekty** usuwa kształty; **Ukryj obiekty** pomija ich obrysy tylko w podglądzie.
* **Ukryj obraz** w oknach **Wektoryzacja obrazu** i **Obrysuj w stylu** pokazuje w podglądzie sam wynik.
* **Obrazy rysowane liniami:** obraz położony na warstwie raz przełącza ją na rysowanie **Obraz** (można to zmienić z powrotem), a wtedy sam obraz jest rysowany liniami, według ustawienia **Sposób rysowania obrazu** warstwy: **Rastrowane wiersze**, **Kropki** albo **Kreskowanie według tonu**. Na warstwie z innym sposobem rysowania obraz jest tylko pokazywany, nie rysowany. Zobacz [Warstwy i pisaki](Warstwy-i-pisaki#sposoby-rysowania).

## Rozmieszczanie, kopiowanie i generowanie

Menu **Wstawianie** zawiera narzędzia lewej palety, które wstawiają obiekty (**Prostokąt (R)**, **Elipsa (E)**, **Trójkąt (Y)**, **Gwiazda (S)**, **Wielokąt (G)**, **Serce (K)**, **Spirala (I)**, **Linia (L)**, **Linia łamana / pióro (P)** i **Tekst (T)**; używane narzędzie ma ptaszek), a potem **Generuj kształt…** (generatory wtyczek) i **Online clipart…** (ta pozycja nie ma tłumaczenia).

Polecenia menu **Rozmieść** (takie same w LightCreatorze, MillCreatorze i PenCreatorze):

* **Połącz ścieżki automatycznie…** łączy otwarte ścieżki, których końce są bliżej niż tolerancja; **Zamknij ścieżkę z tolerancją…** zamyka te, których oba końce są tak blisko. **Narożniki dogbone / T-bone…** dodaje wcięcie w każdym ostrym narożniku, żeby okrągły frez w niego sięgnął (to polecenie jest dla frezowania).
* **Tablica siatkowa…** kopiuje zaznaczenie w rzędach i kolumnach. **Tablica kołowa…** układa kopie wokół środka zaznaczenia na *Kąt całkowity* (360° to pełny okrąg), obrócone razem z miejscem albo tylko przesunięte. Powstaje najwyżej 2000 kopii.
* **Kopiuj wzdłuż ścieżki…**: zaznacz kształty, a **na końcu** ścieżkę; kopie stoją co *Odległość* wzdłuż niej i mogą się z nią obracać. **Tekst na ścieżce…**: zaznacz tekst, a na końcu ścieżkę; kontury tekstu są wyginane wzdłuż ścieżki od *Start* (potem to kontury, nie tekst).
* **Przytnij kształtem…**: zaznacz linie, a **na końcu** kształt zamknięty; zostają części wewnątrz (albo na zewnątrz), przecięte tam, gdzie linie przecinają jego kontur. **Usuń duplikaty** usuwa kształty o tym samym konturze na tej samej warstwie (zaznaczone albo cały rysunek). **Rozdziel** robi z każdego konturu osobny kształt. **Uprość…** usuwa punkty leżące w granicach *Tolerancja* od linii.
* **Tekst seryjny…**: zaznacz tekst; zostaje skopiowany w siatce z odliczanym `{n}` albo, z **Wczytaj plik CSV…**, raz na każdy wiersz, a `{1}`, `{2}`… to kolumny. **Kod kreskowy / QR…** kładzie na aktywnej warstwie kod QR albo kod kreskowy Code 39 jako kontury (zrób je dość duże dla pisaka).
* **Rozmieść kształty (nesting)…** układa zaznaczone kształty w rzędach od rogu strony na podanym obszarze, z odstępem (według prostokątów kształtów, nie ich konturów; można pozwolić na obrót o ćwierć). **Pomiar…** pokazuje rozmiar, położenie, pole i długość zaznaczenia, a dla dwóch kształtów odległości między nimi.
* **Wygnij w łuk**: w łuk do góry albo w dół (uśmiech), od lekkiego wygięcia do pełnego koła, można wygiąć wszystko: tekst, kształt, obrazek, grupę albo kilka obiektów razem. Przeciągnij **okrągły uchwyt pod zaznaczeniem** w górę albo w dół: obszar roboczy pokazuje wynik i kąt, *Shift* zmienia kąt co 15°, *Esc* zostawia wszystko bez zmian, a podwójne kliknięcie uchwytu prostuje. Ten sam łuk ustawisz suwakiem we *Właściwości → Łuk* (0° to prosto) albo kątem lub promieniem w oknie **Wygnij w łuk…** (menu *Rozmieść*, prawa belka, menu prawego przycisku). Linia w środku zachowuje długość. Tekst zaznaczony sam **pozostaje tekstem**: jego treść, czcionkę i łuk można później zmienić. Pozostałe obiekty są wyginane razem jako całość i stają się krzywymi (obrazek pozostaje obrazkiem), ale projekt pamięta, czym były: łuk można zmienić w każdej chwili, także po przesunięciu, obróceniu i zapisaniu, a 0° przywraca pierwotne obiekty. Po edycji węzłów wygiętego kształtu albo samego wygiętego obrazka to on staje się nowym oryginałem. Obiekty zablokowane i obszary zagnieżdżania są pomijane. Starsza wersja programu pokaże wygięty tekst prosto, a pozostałe obiekty zostawi wygięte. **Uchwyt z prawej strony zaznaczenia** wygina je dodatkowo w lewo albo w prawo. Oba łuki działają razem, każdy ma własny kąt (↕ i ↔ we *Właściwościach*, dwa wiersze w oknie), a zmiana jednego nie rusza drugiego; podwójne kliknięcie uchwytu usuwa jego łuk. Uchwyty obracają się z obróconym tekstem, więc każdy przeciąga się w stronę, w którą wskazuje.
* **Grupy w grupach**: *Rozmieść → Grupuj* (Ctrl+G) łączy też grupy, do 30 jedna w drugiej, a **Rozgrupuj** (Ctrl+Shift+G / Ctrl+U) rozdziela tylko grupę utworzoną jako ostatnią: to, co było zgrupowane wcześniej, zostaje zgrupowane. Gdy zaznaczysz lub utworzysz grupę, prawy panel przełącza się na kartę **Grupy** z drzewem jej grup; po odznaczeniu wraca karta, która była widoczna wcześniej (inna karta wybrana w międzyczasie zostaje). Kliknięcie w niej grupy lub obiektu zaznacza na obszarze roboczym tylko ten element; można go przesuwać, obracać i zmieniać, mimo że należy do grupy. Ctrl lub Shift dodaje do zaznaczenia, a strzałka zwija grupę. Dwukrotne kliknięcie grupy (albo ołówek) pozwala ją nazwać. *Rozgrupuj* z jednym obiektem wybranym w drzewie wyjmuje go z grupy, w której leży.
* **Obszary grupowania** (Nesting areas): prawy przycisk myszy na prostokącie → **Zamień w obszar grupowania** robi z niego miejsce do upakowania kształtów. Jest rysowany zieloną przerywaną linią z numerem (*Obszar grupowania 1*, *2*… w kolejności utworzenia) i nigdy nie jest wypalany, frezowany ani rysowany, obrysowywany ramką, eksportowany ani drukowany. Zaznacz kształty i kliknij **Upakuj w obszarze grupowania** na dole prawej belki (także w menu *Rozmieść* i w menu podręcznym): zmieści się tam jak najwięcej z nich, według prawdziwych obrysów, z ominięciem tego, co już tam leży, z *Odstępem* z **Rozmieść kształty (nesting)…**. Jeśli dzięki temu zmieści się ich więcej, są obracane w lewo lub w prawo o dowolny kąt; *Obracanie* w **Rozmieść kształty (nesting)…** pozwala to ograniczyć do ćwierci obrotu albo wyłączyć (materiał ze słojami). Reszta zostaje zaznaczona na swoim miejscu. Gdy obszarów jest kilka, okno pyta, który wypełnić (obszar pod myszą jest podświetlony), chyba że obszar jest zaznaczony razem z kształtami. **Przywróć prostokąt** w tym samym menu podręcznym zamienia go z powrotem w zwykły prostokąt.

**Plik → Eksportuj → Eksportuj zaznaczenie jako SVG…** / **Eksportuj zaznaczenie jako DXF…** zapisuje zaznaczone kształty (wszystkie, gdy nic nie jest zaznaczone).

## Nakładka z kamery (menu Widok) i okno wektoryzacji

**Widok → Nakładka z…** kładzie zdjęcie, plan albo skan **pod rysunkiem** (**Wczytaj obraz…**) albo obraz na żywo z kamery urządzenia (**Włącz kamerę**, **Zatrzymaj klatkę**; także przycisk **Nakładka** na karcie kamery). Zaznacz wyrównywanie i przeciągnij cztery narożniki obrazu na narożniki materiału albo obszaru roboczego (obraz podąża za nimi z przekształceniem perspektywicznym) albo podaj **Punkty odniesienia**, które zostają przy urządzeniu. Przezroczystość (krycie), pokazywanie, powrót do obszaru roboczego, odbicia, obrót i usuwanie są w tym samym oknie, a **Widok → Pokaż nakładkę z kamery** pokazuje ją lub ukrywa. Obraz jest zapisywany w projekcie. W oknie **Wektoryzacja obrazu** obraz można przybliżać kółkiem myszy albo przyciskami **Powiększ**, **Pomniejsz** i **Resetuj widok**, a zielony przycisk **Wektoryzuj** tworzy kontury.

## Panel boczny

* Przeciągnij zakładkę, żeby ustawić ją w innym miejscu (kolejność jest zapamiętywana, także w kopii zapasowej). Mała strzałka po lewej stronie zakładek chowa panel; zostaje wąski pasek z nazwami zakładek, a kliknięcie nazwy otwiera panel na tej zakładce.
* Zakładki: **Właściwości**, **Warstwy**, **Urządzenie**, **Sterowanie**, **Konsola**, **Clipart**, **Opis**, **Kamera** (gdy urządzenie ma włączoną kamerę) i zakładka każdej wtyczki, która ma ustawienia.

## Karty i panele

Krok po kroku: [Panele i karty](Panele-i-karty).

Każdy otwarty rysunek, **Podgląd**, G-code projektu jako tekst (**Podgląd G-code: nazwa.nc**), **Analiza G-code** pliku i **Widok z kamery** to **karty** nad obszarem roboczym.

* **Widok → Podziel widok: obok siebie** albo **Podziel widok: jeden nad drugim** dzieli obszar roboczy na najwyżej **trzy panele**; **Jeden widok** zbiera wszystkie karty z powrotem razem. Każdy panel ma własny pasek kart, z **+** dla nowego rysunku.
* **Przeciągnij kartę** do innego panelu (albo w obrębie paska w inne miejsce). Albo użyj jej menu (prawy przycisk): **Przenieś na panel N** (inne panele i nowy, gdy jest miejsce, a w panelu zostaje inna karta), **Otwórz w osobnym oknie** (dla podglądu, tekstu G-code i widoku z kamery; okno pamięta swoje miejsce, a **Wróć do głównego okna** albo zamknięcie okna przywraca kartę) i **Zamknij kartę**. Kliknięcie karty środkowym przyciskiem też ją zamyka.
* Przeciągnij linię między dwoma panelami, żeby zmienić ich rozmiary; dwuklik na niej je wyrównuje.
* Zamknięcie ostatniej karty panelu zamyka panel, a pozostałe się zsuwają.
* Nic nie otwiera się dwa razy: otwarcie projektu, który już jest otwarty, pokazuje jego kartę, a projekt ma jeden podgląd, jeden widok z kamery i jeden tekst G-code.
* Jeden rysunek jest **aktywny**: na nim działają narzędzia, menu i klawisze. Rysunek w innym panelu jest pokazany do oglądania, z własnym przybliżeniem; kliknięcie robi z niego aktywny.
* Układ paneli jest zapamiętywany.

## Karta z tekstem G-code

**Podgląd G-code** (przycisk obok **Zapisz G-code**) robi program projektu (z włączonymi postprocesorami) i pokazuje go **jako tekst w karcie**, pokolorowany (słowa G i M, osie, prędkości, komentarze) i otwarty do edycji. **Zapisz G-code** w karcie zapisuje go do pliku; **Wygeneruj ponownie** robi go od nowa z projektu (przy zmianach najpierw pyta **Stracić zmiany?**); **Analizuj** pokazuje jego ścieżki w karcie **Analiza G-code**. Karta ze zmianami pokazuje *Zmieniony ręcznie* i kropkę, a przy zamykaniu pyta, czy je zapisać. Bez zmian tekst jest robiony od nowa sam po zapisaniu projektu, zmianie notatek, zmianie ustawienia urządzenia albo zmianie postprocesorów. **Ustawienia → Opcje widoku… → Podgląd G-code po zapisaniu** (domyślnie wyłączone) otwiera zapisany plik w analizie po każdym **Zapisz G-code**.

**Numery wierszy i etapy:** po lewej stoją numery wierszy (tylko na ekranie, nigdy w pliku), a każdy kształt ma swoją nazwę (**Kształt 1**, **Kształt 2**…) obok swojego pierwszego wiersza. Lista **Etapy** po prawej ma małe okienko dla początku, strony A i B, każdej warstwy, elementu i kształtu, każdego zatrzymania (M0) i końca zadania: kliknięcie przenosi jego wiersz na górę tekstu. Etap pierwszego widocznego wiersza jest podświetlony.

**Zwijanie, podgląd jednego kształtu, kolory i czcionka:** strzałka przy numerze wiersza, w którym zaczyna się blok (strona, element, warstwa, przejście, kształt, przejście kształtu), zwija blok do tego wiersza, a obok widać, ile wierszy ukrywa; kliknięcie tam rozwija go z powrotem. Prawy przycisk na etapie z listy zwija go lub rozwija, a **Podgląd** otwiera okienko z samym tym kształtem na materiale całej pracy, tak jakby tylko on miał być wykonany, z jego długością cięcia i czasem. Edytor ma kolory schematu kolorów; krój pisma (Noto Sans Mono, JetBrains Mono, IBM Plex Mono, Fira Mono) i rozmiar ustawia się w **Ustawienia → Opcje programu → Edytor G-code**, wspólnie dla wszystkich programów.
* **Zapisz i Anuluj:** w **Ustawienia → Opcje programu** krój i rozmiar czcionki są stosowane po zapisaniu lub zamknięciu okna; **Anuluj** na dole okna przywraca opcje sprzed jego otwarcia.
* **Obiekty poza obszarem roboczym:** praca składa się tylko z tego, co choć częściowo leży na obszarze roboczym. Przy otwarciu podglądu i pokazaniu G-code na dole okna pojawia się informacja, ile obiektów leży całkiem poza obszarem roboczym (albo poza obszarami roboczymi stron lub ścian) i nie wchodzi do pracy, oraz ile wychodzi poza jego krawędź (wchodzą do pracy, ale maszyna może nie sięgnąć do całości); × ją zamyka. Ptaszek *Nie pokazuj więcej w tej sesji* ukrywa ją dla tego projektu, aż zostanie otwarty ponownie. Przed startem pracy okno najpierw pyta: **Kontynuuj** (zielony) ją uruchamia, **Anuluj** (niebieski) nie; z zaznaczonym *Nie pokazuj więcej w tej sesji* **Kontynuuj** uruchamia też kolejne prace projektu bez pytania.

## Opcje widoku

**Liczby obszaru roboczego:** linijki, siatka (i przyciąganie do niej), położenie wskaźnika na pasku stanu oraz **X** i **Y** we Właściwościach liczą od zera maszyny, tak jak G-code. Przy zerze z przodu po lewej 0 jest w lewym dolnym rogu obszaru roboczego, a Y rośnie w górę; przy zerze w innym rogu liczby idą od tego rogu, tak jak liczy maszyna. **X** i **Y** zaznaczenia to jego róg najbliższy zera (lewy dolny, gdy Y rośnie w górę).

**Ustawienia → Opcje widoku…** ma siatkę główną i pomocniczą, kolory obszaru roboczego i przestrzeni wokół niego, grubość linii oraz:

* **Pokaż nazwy warstw** (domyślnie wyłączone): rząd warstw pod obszarem roboczym pisze nazwę warstwy z kształtami obok jej koloru (długie nazwy są skracane, pełna jest w podpowiedzi; rząd przewija się w bok, gdy brakuje miejsca).
* **Podgląd G-code po zapisaniu** (domyślnie wyłączone): zobacz wyżej.
* **Pokaż nazwy zmiennych** (domyślnie wyłączone): obok etykiety każdego pola, które ma zmienną dla własnego G-code, jej nazwa jest pokazana kursywą w nawiasie, np. *(machine_name)* obok nazwy urządzenia albo *(layer_name)* obok nazwy warstwy; kliknięcie kopiuje `{machine_name}` do schowka, gotowe do wklejenia w pole własnego G-code (zobacz [Sterowanie maszyną](Sterowanie-maszyna#uruchamianie-zadania)).

## Presety warstw

**Zapisz preset…** i **Wczytaj preset** nad ustawieniami warstwy otwierają okno **Presety warstw**: ustawienia pisaka warstwy są zachowywane pod nazwą i można je później nałożyć na dowolną warstwę. Zobacz [Warstwy i pisaki](Warstwy-i-pisaki#presety-warstw).

## Linijka, zaznaczenie i pasek węzłów

* **Linijka (M):** narzędzie po **Pomniejsz (X)** w palecie. Przeciągnij od jednego punktu do drugiego albo kliknij dwa punkty: linia nad rysunkiem pokazuje długość, ΔX, ΔY i kąt, w jednostkach programu. Punkt blisko węzła kształtu bierze sam węzeł (w przeciwnym razie siatkę, gdy przyciąganie jest włączone). Kliknięcie prostego odcinka kształtu (boku prostokąta, linii) mierzy ten odcinek. Pomiar zostaje do następnego, **Esc** albo zmiany narzędzia; w rysunku nic się nie zmienia.
* **Prawy przycisk z narzędziem** (kształt, pióro, edycja węzłów, linijka…) działa jak podwójne **Esc**: wraca do **Zaznaczania (V)** bez zaznaczenia; linia rysowana piórem jest najpierw kończona. Przy narzędziu zaznaczania prawy przycisk otwiera menu podręczne jak dotąd.
* **Kilka zaznaczonych obiektów:** oprócz ramki całego zaznaczenia każdy obiekt ma własną cienką, przerywaną ramkę.
* **Pasek węzłów** pokazuje klawisze po nazwach: **Narożnik (C)**, **Na linię (L)**, **Na krzywą (S)**, **Dodaj węzeł (I)**, **Usuń węzeł (D)**, **Zaokrąglij (R)**, **Rozdziel (B)**. Nie ma już **Otwórz / zamknij**: **Rozdziel (B)** otwiera ścieżkę, a zamyka się ją, upuszczając jeden koniec na drugi.
* **Warstwa, która nie jest wykonywana** (z wyłączonym wyjściem), pokazuje swoje obiekty wyblakłe w stronę koloru obszaru roboczego.

## Podgląd: przyciski i wymiary

* Opcje paska podglądu to **przyciski**: jasnoniebieskie, gdy są włączone (jak przycisk widoku z kamery), kliknięcie włącza je albo wyłącza.
* **Wymiary** pokazuje wymiary zadania jak na rysunku technicznym: szerokość i wysokość całości, każdej części (gdy jest ich kilka) i odległość całości od zera maszyny, gdy zero jest w obrazie.

* **Obrazy:** wczytywany jest też TIFF (`.tif`, `.tiff`), tak jak PNG, JPEG, BMP, GIF i WebP.

## Wymiary na obszarze roboczym, linijka i menu węzłów

* **Wymiary** (przycisk obok **Ścieżek** na pasku nad obszarem roboczym) pokazuje rysunek jak na rysunku technicznym: szerokość i wysokość całości i każdego obrysu (zewnętrznego i otworów kształtu, każdego osobno) oraz średnice okrągłych, te same nazwane raz (**4 × Ø 6**). W rysunku nic się nie zmienia.
* **Linijka (M)** bierze węzeł kształtu (oznaczony kwadratem), środek odcinka (romb) albo środek okręgu lub elipsy (kółko). Kliknięcie okręgu pokazuje jego promień od środka do klikniętego punktu i średnicę; elipsy oba promienie i promień do punktu; krzywej jej długość, a gdy krzywa jest łukiem okręgu, promień wodzący od środka do klikniętego punktu i jego długość.
* **Edycja węzłów:** prawy klik na węźle albo odcinku otwiera menu z poleceniami paska węzłów; **Gładki** ma klawisz **G**, a promień **Zaokrąglij (R)** stoi za tym przyciskiem.

## Jednostki

* **Ustawienia → Opcje programu… → Jednostki** wybiera jednostki, w których program pokazuje długości: milimetry, centymetry, metry, cale albo stopy, albo **Jak w urządzeniu**. Używają ich rozmiary we **Właściwościach**, linijka, **Wymiary** na rysunku i w podglądzie oraz rysunek techniczny.
* **Jednostki urządzenia** (milimetry albo cale, w oknie urządzenia) to jednostki maszyny: w nich jest zapisany G-code. Urządzenie w calach dostaje **G20** i wszystkie długości oraz posuwy w calach; urządzenie w milimetrach **G21** i milimetry. Upewnij się, że to jednostki, w których pracuje sterownik.
* Gdy urządzenie liczy w innym systemie niż program (cale wobec milimetrów), wymiary i linijka pokazują oba: najpierw jednostki programu, w nawiasie jednostki maszyny, na przykład **25.4 mm [1.000"]**.

## Nóż wleczony

Ploter może ciąć **nożem wleczonym** (folia, papier, karton, szablony) zamiast rysować pisakiem: w oknie urządzenia, na stronie **Pisak**, zaznacz **Narzędziem jest nóż wleczony**.

* **Nóż:** nóż z **biblioteki noży** ustawia naraz **przesunięcie czubka** (jak daleko czubek ostrza wlecze się za jego osią), naroża i docięcie; gotowe to ostrza 30°, 45° i 60° (0,15, 0,25, 0,5 mm) oraz nóż wleczony w uchwycie maszyny CNC. Dokładne przesunięcie podaje producent ostrza. **Biblioteka noży…** (także **Ploter → Biblioteka noży…**) otwiera bibliotekę: gotowego noża nie można zmienić, ale **Kopiuj** tworzy własny, z nazwą, wartościami i notatkami, zapisywany z ustawieniami programu (i w jego kopii zapasowej). Wartości w urządzeniu są jego własne: zmiana w bibliotece nie zmienia urządzenia, które wzięło nóż wcześniej.
* Program koryguje przesunięcie: oś idzie przed czubkiem, a na narożu ostrzejszym niż **Obracaj na narożach ostrzejszych niż** (domyślnie 15°) obchodzi naroże po małym łuku, więc ostrze obraca się w miejscu i naroże zostaje ostre. Każde cięcie zaczyna się od obrócenia ostrza z kierunku, w którym zostało po poprzednim cięciu, a zamknięty obrys jest cięty dalej za początek o **Tnij dalej za początkiem** (0,5 mm), żeby się domknął.
* Otwory są cięte przed częściami wokół nich, więc część trzyma się materiału, dopóki nie zostanie wycięta. Nóż tnie tylko obrysy: wypełnienia i obrazy są pomijane (podgląd o tym mówi), a obrysy mniejsze niż mniej więcej cztery przesunięcia wychodzą zaokrąglone (ostrzeżenie).
* **Ploter sam koryguje przesunięcie:** większość ploterów do folii (HPGL) robi to w sterowniku; zaznacz to, a obrysy będą cięte tak, jak są narysowane.
* Ostrze opuszcza się i podnosi jak pisak: przy osi Z **dół** to głębokość cięcia.
* Podgląd rysuje ścieżkę osi na szaro, a to, co tnie czubek, kolorem warstwy.

Jeszcze nie sprawdzone na prawdziwym ploterze: pierwsze cięcie zrób na zbędnym kawałku. Całość, z biblioteką noży i poleceniami HPGL plotera tnącego: [Nóż wleczony](Noz-wleczony).
* **Rozmieść kształty (nesting)…** (Nest shapes…) układa zaznaczone kształty na obszarze *Szerokość obszaru* × *Wysokość obszaru* od rogu strony, z *Odstępem* między nimi. Z **Według prawdziwych obrysów** (domyślnie włączone) układa je według prawdziwych kształtów: mała część trafia do otworu dużej, L w narożnik innego, grupa zostaje jedną częścią, a **Obracanie** pozwala obracać o *Dowolny kąt* (gdy dzięki temu zmieści się więcej; domyślnie) albo tylko o pół, ćwierć lub ósmą część obrotu. **Co się nie mieści, idzie na nowe arkusze** kładzie resztę na nowych arkuszach: każdy arkusz to nowa karta z tymi samymi warstwami i materiałem (zapisz ją i wykonaj po tej); bez tego to, co się nie mieści, zostaje na miejscu. Po wyłączeniu kształty są układane według prostokątów w rzędach (*Pozwól obracać* kładzie wysoki kształt).
