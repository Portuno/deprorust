# Lo que falta pasar a Rust

El núcleo manda. Lo que está acá ya corre en el binario. Lo que sigue espera, en el orden del port, porque cada pieza se apoya en la anterior. No se porta todo junto y el esquema de la 1.0 no se rediseña en el camino.

## Ya está

- El espacio: un SQLite por portador, la cuenta del creador y el trato.
- El turno: se guarda, sobrevive al cierre y, si hay clave, lo contesta NaN.
- El día: la fecha y una nota.
- El corpus: las fuentes de fábrica, la búsqueda con cita y la ingesta de una nota, un `.txt` o un `.md` partido por sección.
- Entidades, memoria y misiones del jugador. Una entidad repetida no se duplica. Corregir un recuerdo deja la versión vieja. Hay una sola principal vigente. Las side quests dichas dos veces tampoco se duplican. Todavía no hay escriba automático ni runs.
- La liga: el bus, el roster, el tick, el gerente de un proyecto y el auditor. Un buscador local cita el corpus o falla. Tres éxitos lo pasan a activo. Mastropiero no se forja. El motor de las demás clases, salvo generativo, gerente y clasificador, todavía es local y corto.
- Rutinas y calendario. A las 08:00 del lunes, si no hay primarias, las metas vigentes se vuelven primarias. A las 08:30 el saludo, a las 22:30 el cierre, el domingo a las 21:00 el reporte. El calendario lee un ICS pegado o una URL, con día entero y repetición semanal. El resto de las rutinas de la 1.0 espera a sus órganos.
- El chat con herramientas, cuando hay NaN: buscar el archivo, ver misiones, roster y memoria, recordar, forjar, publicar y tick. Como máximo seis vueltas. Falta el streaming y la aprobación de lo destructivo.

## El resto

Academia, salud, plata y redes, de a uno. Cada uno es un órgano periférico: no cambia el núcleo y no se adelanta a la liga.
