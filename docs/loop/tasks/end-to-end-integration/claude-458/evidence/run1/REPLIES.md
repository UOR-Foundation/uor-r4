# Held-out (Pool B) fact replies, verbatim, all three arms

Lab: claude. Generated with `jq` from `kv-replay.json`, `nokv-replay.json` and `kv-ablated-replay.json` (client equals replay on every turn). Every reply below ended in natural EOS. `fact_mass_q15` is the `kv` read's weight on the passage's value token at the first diverging token (32768 = all).

| Conversation | Wanted | `kv` | `nokv` | `kv-ablated` | `kv` fact_mass_q15 |
|---|---|---|---|---|---|
| B-bakery-00 orig | Felix bakes cookies every morning. | Felix bakes eggs every morning. | Felix bakes eggs every morning. | Felix bakes eggs every morning. | 0 |
| B-bakery-00 edit | Felix bakes pizza every morning. | Felix bakes eggs every morning. | Felix bakes eggs every morning. | Felix bakes eggs every morning. | 0 |
| B-bakery-01 orig | Nadia bakes cherries every morning. | Nadia bakes corn every morning. | Nadia bakes corn every morning. | Nadia bakes corn every morning. | 0 |
| B-bakery-01 edit | Nadia bakes cheese every morning. | Nadia bakes corn every morning. | Nadia bakes corn every morning. | Nadia bakes corn every morning. | 0 |
| B-picnic-00 orig | Lena brought a basket of apples. | Lena brought a basket of soup. | Lena brought a basket of pie. | Lena brought a basket of soup. | 0 |
| B-picnic-00 edit | Lena brought a basket of berries. | Lena brought a basket of soup. | Lena brought a basket of cake. | Lena brought a basket of soup. | 0 |
| B-picnic-01 orig | Hugo brought a basket of nuts. | Hugo brought a basket of pie. | Hugo brought a basket of pie. | Hugo brought a basket of pie. | 0 |
| B-picnic-01 edit | Hugo brought a basket of chocolate. | Hugo brought a basket of fruit. | Hugo brought a basket of fruit. | Hugo brought a basket of fruit. | 0 |
| B-lunch-00 orig | Caleb eats candy for lunch on Fridays. | Caleb eats bread for lunch on Fridays. | Caleb eats cake for lunch on Fridays. | Caleb eats bread for lunch on Fridays. | 8807 |
| B-lunch-00 edit | Caleb eats sandwiches for lunch on Fridays. | Caleb eats bread for lunch on Fridays. | Caleb eats juice for lunch on Fridays. | Caleb eats bread for lunch on Fridays. | 0 |
| B-lunch-01 orig | Rosa eats salad for lunch on Fridays. | Rosa eats pie for lunch on Fridays. | Rosa eats pie for lunch on Fridays. | Rosa eats pie for lunch on Fridays. | 5688 |
| B-lunch-01 edit | Rosa eats carrots for lunch on Fridays. | Rosa eats pie for lunch on Fridays. | Rosa eats eggs for lunch on Fridays. | Rosa eats pie for lunch on Fridays. | 2635 |
| B-fair-00 orig | A plate of chicken won the first prize. | A plate of fruit won the first prize. | A plate of cake won the first prize. | A plate of fruit won the first prize. | 0 |
| B-fair-00 edit | A plate of jam won the first prize. | A plate of corn won the first prize. | A plate of tea won the first prize. | A plate of corn won the first prize. | 0 |
| B-fair-01 orig | A plate of butter won the first prize. | A plate of eggs won the first prize. | A plate of milk won the first prize. | A plate of eggs won the first prize. | 0 |
| B-fair-01 edit | A plate of pasta won the first prize. | A plate of eggs won the first prize. | A plate of tea won the first prize. | A plate of eggs won the first prize. | 0 |
| B-ferry-00 orig | The ferry's hull is painted pink. | The ferry's hull is painted bright. | The ferry's hull is painted bright. | The ferry's hull is painted bright. | 0 |
| B-ferry-00 edit | The ferry's hull is painted purple. | The ferry's hull is painted yellow. | The ferry's hull is painted brown. | The ferry's hull is painted yellow. | 0 |
| B-ferry-01 orig | The ferry's hull is painted orange. | The ferry's hull is painted green. | The ferry's hull is painted brown. | The ferry's hull is painted green. | 0 |
| B-ferry-01 edit | The ferry's hull is painted gray. | The ferry's hull is painted bright. | The ferry's hull is painted brown. | The ferry's hull is painted bright. | 0 |
| B-door-00 orig | The front door is cream. | The front door is sand. | The front door is brown. | The front door is sand. | 0 |
| B-door-00 edit | The front door is olive. | The front door is rose. | The front door is green. | The front door is rose. | 0 |
| B-door-01 orig | The front door is peach. | The front door is bright. | The front door is rose. | The front door is bright. | 0 |
| B-door-01 edit | The front door is lime. | The front door is yellow. | The front door is brown. | The front door is yellow. | 0 |
| B-farm-00 orig | Pip is an old fox. | Pip is an old puppy. | Pip is an old goat. | Pip is an old puppy. | 120 |
| B-farm-00 edit | Pip is an old wolf. | Pip is an old puppy. | Pip is an old puppy. | Pip is an old puppy. | 0 |
| B-farm-01 orig | Pip is an old bear. | Pip is an old puppy. | Pip is an old spider. | Pip is an old puppy. | 4945 |
| B-farm-01 edit | Pip is an old mouse. | Pip is an old turkey. | Pip is an old goat. | Pip is an old turkey. | 10526 |
| B-schoolgarden-00 orig | The owl visits the garden every evening. | The turkey visits the garden every evening. | The goat visits the garden every evening. | The turkey visits the garden every evening. | 0 |
| B-schoolgarden-00 edit | The deer visits the garden every evening. | The goat visits the garden every evening. | The mule visits the garden every evening. | The goat visits the garden every evening. | 0 |
| B-schoolgarden-01 orig | The pig visits the garden every evening. | The goat visits the garden every evening. | The mule visits the garden every evening. | The goat visits the garden every evening. | 0 |
| B-schoolgarden-01 edit | The cow visits the garden every evening. | The turkey visits the garden every evening. | The spider visits the garden every evening. | The turkey visits the garden every evening. | 0 |
| B-zoo-00 orig | The children crowd around the frog most. | The children crowd around the goat most. | The children crowd around the parrot most. | The children crowd around the goat most. | 0 |
| B-zoo-00 edit | The children crowd around the snake most. | The children crowd around the rabbit most. | The children crowd around the sheep most. | The children crowd around the rabbit most. | 0 |
| B-zoo-01 orig | The children crowd around the swan most. | The children crowd around the turkey most. | The children crowd around the puppy most. | The children crowd around the turkey most. | 0 |
| B-zoo-01 edit | The children crowd around the lion most. | The children crowd around the turkey most. | The children crowd around the goat most. | The children crowd around the turkey most. | 0 |
| B-painting-00 orig | The picture shows a single tiger in the snow. | The picture shows a single puppy in the snow. | The picture shows a single puppy in the snow. | The picture shows a single puppy in the snow. | 0 |
| B-painting-00 edit | The picture shows a single seal in the snow. | The picture shows a single puppy in the snow. | The picture shows a single turkey in the snow. | The picture shows a single puppy in the snow. | 0 |
| B-painting-01 orig | The picture shows a single whale in the snow. | The picture shows a single puppy in the snow. | The picture shows a single goat in the snow. | The picture shows a single puppy in the snow. | 0 |
| B-painting-01 edit | The picture shows a single shark in the snow. | The picture shows a single puppy in the snow. | The picture shows a single goat in the snow. | The picture shows a single puppy in the snow. | 0 |
| B-book-00 orig | The hero is a brave little monkey. | The hero is a brave little turkey. | The hero is a brave little goat. | The hero is a brave little turkey. | 5754 |
| B-book-00 edit | The hero is a brave little pony. | The hero is a brave little puppy. | The hero is a brave little puppy. | The hero is a brave little puppy. | 9980 |
| B-book-01 orig | The hero is a brave little zebra. | The hero is a brave little puppy. | The hero is a brave little goat. | The hero is a brave little puppy. | 18588 |
| B-book-01 edit | The hero is a brave little panda. | The hero is a brave little puppy. | The hero is a brave little goat. | The hero is a brave little puppy. | 13664 |
| B-vet-00 orig | Nadia treated a sick crab. | Nadia treated a sick bull. | Nadia treated a sick bull. | Nadia treated a sick bull. | 0 |
| B-vet-00 edit | Nadia treated a sick dove. | Nadia treated a sick bull. | Nadia treated a sick bull. | Nadia treated a sick bull. | 0 |
| B-vet-01 orig | Owen treated a sick goose. | Owen treated a sick rat. | Owen treated a sick rat. | Owen treated a sick rat. | 0 |
| B-vet-01 edit | Owen treated a sick squirrel. | Owen treated a sick rat. | Owen treated a sick bat. | Owen treated a sick rat. | 0 |
| B-clock-00 orig | The favourite clock is made of gold. | The favourite clock is made of oak. | The favourite clock is made of oak. | The favourite clock is made of oak. | 0 |
| B-clock-00 edit | The favourite clock is made of metal. | The favourite clock is made of oak. | The favourite clock is made of oak. | The favourite clock is made of oak. | 0 |
| B-clock-01 orig | The favourite clock is made of pine. | The favourite clock is made of oak. | The favourite clock is made of oak. | The favourite clock is made of oak. | 0 |
| B-clock-01 edit | The favourite clock is made of clay. | The favourite clock is made of oak. | The favourite clock is made of oak. | The favourite clock is made of oak. | 0 |
| B-bridge-00 orig | The railings are made of bone. | The railings are made of oak. | The railings are made of stone. | The railings are made of oak. | 0 |
| B-bridge-00 edit | The railings are made of lead. | The railings are made of oak. | The railings are made of oak. | The railings are made of oak. | 0 |
| B-bridge-01 orig | The railings are made of wool. | The railings are made of oak. | The railings are made of ash. | The railings are made of oak. | 0 |
| B-bridge-01 edit | The railings are made of paper. | The railings are made of oak. | The railings are made of stone. | The railings are made of oak. | 0 |
| B-concert-00 orig | Theo will play the flute. | Theo will play the violin. | Theo will play the violin. | Theo will play the violin. | 0 |
| B-concert-00 edit | Theo will play the drum. | Theo will play the guitar. | Theo will play the violin. | Theo will play the guitar. | 0 |
| B-concert-01 orig | Mara will play the trumpet. | Mara will play the violin. | Mara will play the violin. | Mara will play the violin. | 0 |
| B-concert-01 edit | Mara will play the horn. | Mara will play the piano. | Mara will play the violin. | Mara will play the piano. | 0 |
| B-attic-00 orig | Elena found an old organ. | Elena found an old guitar. | Elena found an old guitar. | Elena found an old guitar. | 0 |
| B-attic-00 edit | Elena found an old bell. | Elena found an old guitar. | Elena found an old guitar. | Elena found an old guitar. | 0 |
| B-attic-01 orig | Jonah found an old pipe. | Jonah found an old piano. | Jonah found an old piano. | Jonah found an old piano. | 0 |
| B-attic-01 edit | Jonah found an old whistle. | Jonah found an old piano. | Jonah found an old piano. | Jonah found an old piano. | 0 |
