# Nouveautés de BoGo

Chaque section « ## X.Y.Z » devient le texte de la version publiée, et la bannière
« Mettre à jour » de BoGo en montre les premières lignes.

## 0.4.4

- Windows : BoGo ne lit plus que la fenêtre du jeu (AoE4 ou GeForce Now), reconnue à son programme. Une autre fenêtre dont le titre parlait d'« Age of Empires IV » (conversation, page web) était prise pour le jeu, et c'est son texte qui était lu.

## 0.4.3

- Comptes de villageois plus stables : un compteur que la lecture a sauté garde sa dernière valeur quelques secondes au lieu de tomber à 0.
- Windows : les chiffres seuls des villageois par ressource (« 1 ») sont reconnus à leur forme, apprise dans les nombres bien lus de la partie (stocks).

## 0.4.2

- Vikings : « maison longue » et « château de Valdemar » écrits en français à côté de leur icône.

## 0.4.1

- Import d'un BO depuis un fichier .json (bouton « 📄 Fichier… »), sans copier-coller.

## 0.4.0

- Les mêmes aides dans tous les modes (classé, personnalisé, contre l'IA) : alertes de répartition et d'inactifs, prochain villageois calculé, « clique ! ».
- Étape rattrapée d'après tes villageois : avec deux paliers de retard ou plus, BoGo saute directement à la bonne étape (jamais au-delà d'un passage d'âge ou d'un TC).
- Retard ou avance sur les temps du BO : « ⏱ 0:25 de retard sur le BO · étape 5 vers 4:05 (prévue 3:40) ».

## 0.3.8

- Population lue même collée à son icône (« € 8/10 ») : sur une partie Mac enregistrée, 99 lectures du panneau sur 146 au lieu de 31.
- Stock de pierre juste (l'icône lue « 4 » est ignorée) ; un stock illisible compte 0 au lieu de faire rejeter tout le panneau.
- Plus jamais une fraction au-dessus du panneau (« 1/9 ») prise pour la population.

## 0.3.7

- Mac : lecture renforcée du panneau des villageois, comme sous Windows (seconde lecture en texte sombre sur fond clair, chiffres seuls de la colonne des villageois lus ensemble).

## 0.3.6

- Bouton ↺ pour recommencer le BO à l'étape 1 (en partie et sur la pastille « BO terminé »).
- Nouvelle partie détectée quand l'horloge du jeu repart de 0:00 : le BO reprend tout seul à l'étape 1 (contre l'IA aussi).

## 0.3.5

- Windows : les villageois par ressource à un seul chiffre (« 3 ») sont lus. BoGo les isole, les aligne sur une ligne et les fait lire ensemble : la lecture de Windows sautait les chiffres seuls.

## 0.3.4

- Windows : le panneau des villageois est lu même quand la ligne de pierre (un « 0 » seul) ne l'est pas ; les villageois par ressource ne sont plus coupés.
- Windows : horloge mieux lue (« 07•.35 », « 307:49 » corrigés) ; une heure impossible n'est jamais retenue.
- Windows : quand le jeu n'est pas au premier plan, BoGo l'affiche (« Jeu en arrière-plan ») au lieu de « Lecture coupée ».
- Mac et Windows : les points de vie d'une unité sélectionnée (« 50/50 ») ne sont plus pris pour la population ; les comptes de 10 villageois et plus sur une ressource sont lus en fin de partie.

## 0.3.3

- Windows : le panneau des villageois est lu deux fois, dont une en texte sombre sur fond clair (ce que la lecture de Windows lit le mieux). Avant, seul un nombre sur dix y était lu.

## 0.3.2

- Windows : la mise à jour ne bloque plus sur « Erreur lors de l'ouverture du fichier en écriture : bogo-vision.exe ». La lecture de l'écran s'arrête avec BoGo et avant chaque installation.

## 0.3.1

- Windows : option « Montrer BoGo dans mes streams et captures d'écran » dans ⚙ (masqué par défaut).

## 0.3.0

- Windows : lecture de l'écran (à l'essai). BoGo lit l'horloge et le panneau des villageois du jeu (Steam, Xbox ou GeForce Now) et avance tout seul, comme sur Mac. Active-la dans ⚙.
- Windows : BoGo n'apparaît pas dans les captures d'écran ni dans un stream.

## 0.2.5

- Windows : BoGo ne fait plus disparaître le jeu en plein écran. Il prévient que le jeu doit être en « Plein écran fenêtré » pour pouvoir s'afficher par-dessus.

## 0.2.4

- Windows : BoGo se remet devant le jeu toutes les 2 secondes quand le jeu passe par-dessus (jeu en plein écran fenêtré / sans bordure).

## 0.2.3

- Mise à jour en haut de ⚙ : version installée et bouton « Rechercher une mise à jour » en premier.

## 0.2.2

- Drapeaux des Vikings et des Écossais.

## 0.2.1

- Villageois par ressource bien mieux lus : les petits chiffres du panneau étaient ignorés par la lecture de l'écran.
- Le panneau de l'unité ou du bâtiment sélectionné (points de vie, attaque) ne fausse plus les comptes.
- Stock de pierre juste : l'icône n'est plus lue comme un « 4 ».

## 0.2.0

- BoGo se met à jour tout seul : une bannière propose chaque nouvelle version, un clic l'installe.
- Signature stable sur Mac : l'autorisation « Enregistrement de l'écran » reste d'une version à l'autre.
- Comptes en direct plus sûrs : jamais de villageois lus sur la mauvaise ligne du panneau du jeu.
- Raccourcis Mac par défaut : Ctrl+Alt (clavier Windows sur Mac).
