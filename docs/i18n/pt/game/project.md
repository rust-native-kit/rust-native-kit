<!-- english: b442d6527ded -->
# O projeto

%%code 1%%

O Studio e o código usam os mesmos arquivos. Como tudo é texto, dá para ver o diff das mudanças e fazer merge.

## game.json

%%code 2%%

`simulation_hz` é quantos passos o relógio do jogo dá por segundo: 60 ou 120. A taxa de quadros da tela pode ser menor ou maior.

## assets.json

Cada arquivo tem um id, e todo o resto usa esse id. Você pode mover ou trocar um arquivo sem mexer em nenhuma cena.

%%code 3%%

- Modelos são arquivos GLB.
- Sons são WAV ou Ogg Vorbis.
- Uma fonte com o id `font` substitui a fonte embutida, que só tem letras latinas e algarismos. As letras que faltam vêm do dispositivo.

Um build converte as imagens para o formato que a GPU lê diretamente: BC7 e BC5 nos computadores, ASTC nos celulares. Assim elas ocupam um quarto da memória.

## Mais de uma cena

%%code 4%%

Para ir de uma cena a outra, dê a um objeto um **Rigid body** com **Fixed** e **Sensor**, e adicione **Level exit**. Escreva `cave` em **Open level**. Deixe vazio para recomeçar a mesma cena. **Change** escolhe a transição: fade, círculo que se fecha ou wipe.

No código, chame `open_level` do seu `ProjectScene`:

%%code 5%%

Os campos que você criou em `ProjectScene` mantêm os valores, então é ali que devem ficar a pontuação e o inventário. Posições, física e menus começam do zero.

Se uma porta leva a uma cena que não existe, o build falha e mostra o nome dela.

## Partes reutilizáveis

Selecione um objeto e escolha **Export** em **Prefabs**. O objeto e tudo o que está abaixo dele viram um arquivo. As cópias que você coloca nas cenas continuam ligadas a ele: uma mudança no arquivo chega a todas, e os valores que você alterou em uma delas são preservados.
