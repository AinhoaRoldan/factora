-- Descuento habitual de cada cliente (se aplica al documento o a las líneas según la configuración).
ALTER TABLE clientes ADD COLUMN descuento TEXT NOT NULL DEFAULT '0';
