<script lang="ts">
  // Editor de texto monoespaciado para plantillas: numeración de líneas sincronizada con el
  // desplazamiento, Tab sangra (dos espacios) y Mayús+Tab quita sangría; Intro mantiene la
  // sangría de la línea. Es un textarea con aspecto propio (sin bordes ni redimensión nativos).

  let {
    id,
    valor = $bindable(),
    etiqueta,
    invalido = false,
    oncambio,
  }: {
    id: string;
    valor: string;
    etiqueta: string;
    invalido?: boolean;
    oncambio?: () => void;
  } = $props();

  const SANGRIA = "  ";

  let area: HTMLTextAreaElement;
  let numeros = $state<HTMLDivElement>();
  let cursor = $state({ linea: 1, columna: 1 });

  const lineas = $derived(valor.split("\n").length);

  function sincronizar() {
    if (numeros) numeros.scrollTop = area.scrollTop;
  }

  function situarCursor() {
    const antes = valor.slice(0, area.selectionStart);
    const partes = antes.split("\n");
    cursor = { linea: partes.length, columna: partes[partes.length - 1].length + 1 };
  }

  /** Sustituye el texto entre `inicio` y `fin` y deja la selección indicada. */
  function reemplazar(inicio: number, fin: number, texto: string, selInicio: number, selFin = selInicio) {
    valor = valor.slice(0, inicio) + texto + valor.slice(fin);
    oncambio?.();
    queueMicrotask(() => {
      area.setSelectionRange(selInicio, selFin);
      situarCursor();
    });
  }

  function teclado(e: KeyboardEvent) {
    const { selectionStart: ini, selectionEnd: fin } = area;
    if (e.key === "Tab" && !e.ctrlKey && !e.altKey) {
      e.preventDefault();
      const inicioLinea = valor.lastIndexOf("\n", ini - 1) + 1;
      if (!e.shiftKey && ini === fin) {
        reemplazar(ini, fin, SANGRIA, ini + SANGRIA.length);
        return;
      }
      // Con selección (o Mayús), sangra o quita sangría a todas las líneas tocadas.
      const bloque = valor.slice(inicioLinea, fin);
      const nuevas = bloque
        .split("\n")
        .map((l) => (e.shiftKey ? l.replace(/^ {1,2}/, "") : SANGRIA + l))
        .join("\n");
      const delta = nuevas.length - bloque.length;
      const primera = e.shiftKey ? Math.max(inicioLinea, ini - (bloque.match(/^ {1,2}/)?.[0].length ?? 0)) : ini + SANGRIA.length;
      reemplazar(inicioLinea, fin, nuevas, primera, fin + delta);
    } else if (e.key === "Enter" && !e.ctrlKey && !e.shiftKey && !e.altKey) {
      e.preventDefault();
      const inicioLinea = valor.lastIndexOf("\n", ini - 1) + 1;
      const sangria = valor.slice(inicioLinea).match(/^[ \t]*/)?.[0] ?? "";
      const texto = "\n" + sangria;
      reemplazar(ini, fin, texto, ini + texto.length);
    }
  }
</script>

<div class={["editor", invalido && "invalido"]}>
  <div class="cuerpo">
    <div bind:this={numeros} class="numeros" aria-hidden="true">
      {#each { length: lineas } as _, i (i)}
        <div class:actual={i + 1 === cursor.linea}>{i + 1}</div>
      {/each}
    </div>
    <textarea
      bind:this={area}
      {id}
      bind:value={valor}
      aria-label={etiqueta}
      aria-invalid={invalido ? "true" : undefined}
      spellcheck="false"
      autocomplete="off"
      wrap="off"
      onscroll={sincronizar}
      onkeydown={teclado}
      onkeyup={situarCursor}
      onclick={situarCursor}
      oninput={() => {
        situarCursor();
        oncambio?.();
      }}
    ></textarea>
  </div>
  <div class="estado" aria-live="off">
    <span>Typst</span>
    <span class="ml-auto tabular-nums">Lín {cursor.linea}, col {cursor.columna} · {lineas} líneas</span>
  </div>
</div>

<style>
  .editor {
    display: flex;
    min-height: 0;
    flex: 1;
    flex-direction: column;
    overflow: hidden;
    border: 1px solid var(--borde);
    border-radius: 0.5rem;
    background: var(--superficie);
  }
  .editor:focus-within {
    border-color: var(--acento);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--acento) 20%, transparent);
  }
  .editor.invalido {
    border-color: var(--peligro);
  }
  .cuerpo {
    display: flex;
    min-height: 0;
    flex: 1;
  }
  .numeros,
  textarea {
    font-family: ui-monospace, "Cascadia Mono", "JetBrains Mono", "DejaVu Sans Mono", monospace;
    font-size: 12.5px;
    line-height: 1.25rem;
    padding-top: 0.5rem;
    padding-bottom: 0.5rem;
  }
  .numeros {
    /* Hueco de la barra de desplazamiento horizontal del texto, para que las líneas cuadren al final. */
    padding-bottom: calc(0.5rem + 10px);
    min-width: 3.25rem;
    overflow: hidden;
    padding-right: 0.625rem;
    padding-left: 0.5rem;
    border-right: 1px solid var(--borde);
    background: var(--fondo);
    color: color-mix(in srgb, var(--texto-secundario) 70%, transparent);
    text-align: right;
  }
  .numeros .actual {
    color: var(--texto);
  }
  textarea {
    flex: 1;
    min-width: 0;
    padding-right: 0.75rem;
    padding-left: 0.75rem;
    border: 0;
    outline: none;
    resize: none;
    background: transparent;
    color: var(--texto);
    tab-size: 2;
    white-space: pre;
    caret-color: var(--acento);
  }
  .estado {
    display: flex;
    height: 1.625rem;
    align-items: center;
    gap: 0.75rem;
    padding: 0 0.75rem;
    border-top: 1px solid var(--borde);
    background: var(--fondo);
    color: var(--texto-secundario);
    font-size: 11px;
  }
</style>
