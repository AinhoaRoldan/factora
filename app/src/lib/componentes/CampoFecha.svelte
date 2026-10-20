<script lang="ts">
  import { untrack } from "svelte";

  // Fecha como texto DD/MM/AAAA (el <input type=date> de WebKitGTK no sigue el tema).
  // `valor` es AAAA-MM-DD o null; acepta también D/M/AA y separadores «.» o «-».
  let {
    id,
    valor = $bindable(),
    invalido = false,
    describedby,
    oncambio,
  }: {
    id: string;
    valor: string | null;
    invalido?: boolean;
    describedby?: string;
    oncambio?: () => void;
  } = $props();

  function aTexto(iso: string | null): string {
    if (!iso) return "";
    const [a, m, d] = iso.split("-");
    return `${d}/${m}/${a}`;
  }

  function aIso(texto: string): string | null | undefined {
    if (!texto.trim()) return null;
    const partes = texto.trim().split(/[/.-]/);
    if (partes.length !== 3) return undefined;
    const [d, m] = partes.map(Number);
    let a = Number(partes[2]);
    if (partes[2].length === 2) a += 2000;
    const f = new Date(Date.UTC(a, m - 1, d));
    if (f.getUTCFullYear() !== a || f.getUTCMonth() !== m - 1 || f.getUTCDate() !== d) return undefined;
    return `${a}-${String(m).padStart(2, "0")}-${String(d).padStart(2, "0")}`;
  }

  let texto = $state(aTexto(valor));
  let malFormada = $state(false);

  $effect(() => {
    // Si el valor cambia desde fuera, se refleja en el campo (sin reaccionar a lo que se teclea).
    const actual = valor;
    untrack(() => {
      if (aIso(texto) !== actual) texto = aTexto(actual);
    });
  });

  function confirmar() {
    const iso = aIso(texto);
    malFormada = iso === undefined;
    if (iso !== undefined) {
      texto = aTexto(iso);
      if (iso !== valor) {
        valor = iso;
        oncambio?.();
      }
    }
  }
</script>

<input
  {id}
  class="entrada tabular-nums"
  placeholder="dd/mm/aaaa"
  inputmode="numeric"
  autocomplete="off"
  spellcheck="false"
  maxlength="10"
  bind:value={texto}
  onblur={confirmar}
  onkeydown={(e) => e.key === "Enter" && confirmar()}
  aria-invalid={invalido || malFormada ? "true" : undefined}
  aria-describedby={describedby}
  title={malFormada ? "Fecha no válida: usa dd/mm/aaaa" : undefined}
/>
