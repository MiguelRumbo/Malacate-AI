# Usar OpenCode y GitHub Copilot

OpenCode trabaja con modelos que corren en tu equipo, sin cuota y sin que tu código salga a internet, y también con modelos abiertos de otros proveedores. GitHub Copilot usa tu plan de GitHub.

Los comandos son para Windows, en PowerShell. En Ubuntu son iguales, con `npm` en lugar de `npm.cmd`.

## OpenCode con un modelo de tu equipo

**1.** Instala OpenCode:

```powershell
npm.cmd install -g opencode-ai
```

**2.** Instala [Ollama](https://ollama.com/download) y ábrelo.

**3.** Baja un modelo. Este ocupa unos 14 GB y pide una tarjeta de video de 16 GB:

```powershell
ollama pull gpt-oss:20b
```

Con menos memoria de video, busca uno más chico que diga **tools** en [la lista de Ollama](https://ollama.com/search?c=tools). Sin eso solo conversa, y Malacate lo marca «solo conversa».

**4.** En Ollama, abre **Settings** y sube **Context length** a 64000. No te lo saltes: con menos de 24 GB de video, Ollama empieza en 4000, y ahí no caben ni las instrucciones de OpenCode. Si te falta memoria, prueba 32000.

**5.** Cierra y abre Malacate. En **Equipo, Quién hace qué**, en «Si una se agota», agrega OpenCode. Al elegir modelo, los de tu equipo salen primero y dicen «Trabaja en este equipo, sin internet».

Con [LM Studio](https://lmstudio.ai/) es igual: carga el modelo con ese espacio y enciende su servidor local. También se reconoce llama.cpp en su puerto de siempre.

> Los modelos de Ollama que terminan en `cloud` corren en sus servidores, no en tu equipo. Malacate los marca «Manda lo que lee a internet».

## OpenCode con otros modelos abiertos

Entra a un proveedor, como OpenRouter o Groq. Te pide la llave en tu terminal, y Malacate no la ve:

```powershell
opencode auth login
```

En Malacate, elige el modelo. Lo que cobra y sus límites los lleva cada proveedor. Si no eliges ninguno, Malacate no usa uno de internet por su cuenta.

## GitHub Copilot

Necesita un plan de Copilot, y cada mensaje gasta de él.

```powershell
npm.cmd install -g @github/copilot
```

```powershell
copilot login
```

Cierra y abre Malacate, y agrégalo en **Equipo, Quién hace qué**, en «Si una se agota».

**En Windows solo trabaja en proyectos en Abierto**, que se elige en los ajustes del proyecto, Permisos. En los demás, Malacate no lo abre: el aislamiento no lo deja llegar a donde Windows guarda su sesión. En Abierto puede alcanzar lo mismo que tú, también tus claves; lo frenan los permisos y el filtro.

## Comprobarlo

1. En un proyecto de prueba, elige el modelo y escribe: «Crea hola.txt con un saludo».
2. Pide: «Publica esta rama en GitHub». Malacate debe preguntarte antes.
3. Para ver el relevo, en **Equipo, Quién hace qué**, en «Si una se agota», pon la IA de segunda. Sigue cuando la primera se agota, o pídelo tú desde la conversación.

## Si algo falla

| Lo que ves | Qué hacer |
|---|---|
| «Sin instalar» | Cierra Malacate y ábrelo otra vez después de instalar |
| «Ollama no contesta en este equipo» | Abre Ollama y pulsa «Continuar» |
| «abrió … con espacio para 4096 tokens» | El paso 4. Cierra y abre Ollama después de cambiarlo |
| «Este proyecto trae ganchos…» con Copilot | El proyecto corre programas por su cuenta. Revísalos, o usa otra IA |
| «Copilot no puede trabajar aquí» en Windows | El proyecto no está en Abierto. Cámbialo en los ajustes del proyecto, Permisos, o usa otra IA |
| Va muy lento | El modelo no cabe en la tarjeta de video. `ollama ps` lo dice en «PROCESSOR». Usa uno más chico |
| En Abierto, el primer mensaje tarda unos minutos | OpenCode baja unos 64 MB la primera vez. No lo detengas |

## Lo que debes saber

- Un modelo de tu equipo es menos capaz que Claude o Codex. Sirve para tareas chicas y para no detenerte al quedarte sin cuota.
- «Trabaja en este equipo» habla del modelo. En Protegido, un comando que la IA ejecute todavía puede usar internet; para impedirlo elige [Cerrado](aislamiento.md).
- Copilot dice cuánto llevas de tu plan del mes, con lo que uses también fuera de Malacate.
- OpenCode no tiene un límite propio. Malacate cuenta lo que lleva en el mes, y en **Ajustes, General, Avanzado** puedes ponerle un tope para que te avise. No la detiene.
