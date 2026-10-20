import { mount } from "svelte";
import "./app.css";
import App from "./App.svelte";

// El menú contextual del navegador («Recargar», «Inspeccionar»…) delata la web embebida;
// solo se conserva en los campos editables, donde sirve para copiar y pegar.
document.addEventListener("contextmenu", (evento) => {
  const destino = evento.target as Element | null;
  if (!destino?.closest("input, textarea, [contenteditable='true']")) evento.preventDefault();
});

const app = mount(App, { target: document.getElementById("app")! });

export default app;
