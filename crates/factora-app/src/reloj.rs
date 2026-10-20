use chrono::NaiveDate;

/// Puerto: fecha actual (inyectable para que las pruebas sean deterministas).
pub trait Reloj: Send + Sync {
    fn hoy(&self) -> NaiveDate;
}

/// Reloj del sistema, en hora local.
#[derive(Debug, Clone, Copy, Default)]
pub struct RelojSistema;

impl Reloj for RelojSistema {
    fn hoy(&self) -> NaiveDate {
        chrono::Local::now().date_naive()
    }
}

/// Reloj parado en una fecha (pruebas y simulaciones).
#[derive(Debug, Clone, Copy)]
pub struct RelojFijo(pub NaiveDate);

impl Reloj for RelojFijo {
    fn hoy(&self) -> NaiveDate {
        self.0
    }
}
