# Ouroboros ECS

Ez egy Entity Component Systeme röviden ECS.

## Alap fogalmak

> *Ezek ahhez a projekthez specifikusak*

| Fogalom | jelentés |
| --- | --- |
| `ECS` | Entity Component Systeme, ez egy obiektum ami tárolja a `Component`-eket. |
| `Component` | Ez egy SOA(Struct Of Arrays) implementáció, az `ECS`-nek a része, több is lehet belőlle, `Record`-okból álnak. |
| `Record` | `Component`-ben lévő adat "sor", a `Record` az `id` oszloppal egy `Entity`-re hivatkozik, az `id` egyedi és nem ismétlődhet abban a `Component`-ben. |
| `Entity` | A `Record`-ok hivathoznak rá, meta fogalom nem egy létező obiektum. |
| `MutSystem` | Egy `Component`-hez hozzá rendelt fügvény ami frissíti a `Component`-ben tárolt értékeket. |
| `VoidSystem` | IDK nem tudom hogy kell-e |
| `Systems` | A különböző `*System`-ek gyűjtő enum-ja |
| `GodMutSystem` | `ECS`-hez hozzá rendelt fügvény ami az egész `ECS`-t tudja változtatni, a többi `Systems` elött fut le |
| `GodVoidSystem` | `ECS`-hez hozzá rendelt fügvény az egész `ECS`-t látja de nem tudja változtatni, a többi `Systems` elött fut le |
| `GodSystems` | A különböző `God*System`-ek gyűjtő enum-ja |
| `RefECS` | Egy kibelezet nem változtatható `ECS`, nincs benne `GodSystems` |
| `RefComp` | Egy kibelezet nem változtatható `Component`, nincs benne `Systems` |
| `Simple Fild` | Az `ECS`-nek az eleme de nem `Component`, a `Systems` csak olvasni tudja, a `GodSystems` módosítani is tudja. |

## Macro Struktúra

```
ECS_Builder!{
  $<ECS_name>{
    Comp $<Component_name>{
      item: type
      ...
      ...
    },
    Comp $<Component_name>{
      item: type
      ...
      ...
    },
    item: type,
    ...
    ...
  }
}
```
 Az `id_counter` és `systems` elemek statikusan benne vannak nem lehet nélkülük létre hozni az `ECS`-t.
 A `Component`-ek mellet lehet `Simple Fild` változókat hozzá.

## Felépítés és Használati javaslatok

 Az `Component`-eknél az általános AOS(Array Of Structs) helyett a SOA(Struct Of Arrays) amivel efektívebb változó lekérdezéseket lehet elérni.

[AOS vs SOA](https://www.intel.com/content/www/us/en/developer/articles/technical/memory-layout-transformations.html)

[Wikipédia](https://en.wikipedia.org/wiki/AoS_and_SoA)

 Memóriában:
 ```
 AOS:
 xyzxyzxyzxyz

 SOA:
 xxxxyyyyzzzz
 ```

> ### AI Használat
> AI csak search engine jellegűen vagy ötletelésre volt használva, a kód bázisban **NINCS** AI által generált kód!
