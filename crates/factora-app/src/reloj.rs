use chrono::{DateTime, FixedOffset, NaiveDate};

/// Puerto: fecha y hora actuales (inyectable para que las pruebas sean deterministas).
pub trait Reloj: Send + Sync {
    fn hoy(&self) -> NaiveDate;

    /// Fecha y hora con su huso horario (registros de Veri*factu).
    fn ahora(&self) -> DateTime<FixedOffset>;
}

/// Reloj del sistema, en hora local.
#[derive(Debug, Clone, Copy, Default)]
pub struct RelojSistema;

impl Reloj for RelojSistema {
    fn hoy(&self) -> NaiveDate {
        chrono::Local::now().date_naive()
    }

    fn ahora(&self) -> DateTime<FixedOffset> {
        chrono::Local::now().fixed_offset()
    }
}

/// Reloj parado en una fecha, a las 12:00 en hora peninsular de invierno (pruebas y simulaciones).
#[derive(Debug, Clone, Copy)]
pub struct RelojFijo(pub NaiveDate);

impl Reloj for RelojFijo {
    fn hoy(&self) -> NaiveDate {
        self.0
    }

    fn ahora(&self) -> DateTime<FixedOffset> {
        let huso = FixedOffset::east_opt(3600).expect("desplazamiento válido");
        self.0.and_hms_opt(12, 0, 0).expect("hora válida").and_local_timezone(huso).single().expect("hora inequívoca")
    }
}
