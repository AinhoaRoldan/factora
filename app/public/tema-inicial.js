// Aplica el tema guardado antes de pintar, para evitar un destello del tema equivocado.
try {
  const tema = localStorage.getItem("factora.tema");
  if (tema === "claro" || tema === "oscuro") document.documentElement.dataset.tema = tema;
} catch {
  // Sin almacenamiento local: se sigue la preferencia del sistema.
}
