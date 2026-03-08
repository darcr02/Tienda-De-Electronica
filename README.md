🛒 Tienda de Accesorios Electrónicos – Smart Contract (Solana + Anchor)

Este proyecto implementa un smart contract en la blockchain de Solana utilizando el framework Anchor, que permite gestionar una tienda de accesorios electrónicos.

El contrato permite:

Crear una tienda

Agregar accesorios al inventario

Eliminar accesorios

Cambiar disponibilidad de productos

Ver el inventario completo

Todo se almacena on-chain en una cuenta PDA de Solana.

📦 Tecnologías utilizadas

Rust

Anchor Framework

Solana Blockchain

PDA (Program Derived Addresses)

📂 Estructura del programa

El programa contiene tres estructuras principales:

1️⃣ TiendaElectronica

Representa la tienda creada por el propietario.

Campos:

Campo	Tipo	Descripción
nombre	String	Nombre de la tienda
owner	Pubkey	Propietario de la tienda
accesorios	Vec	Lista de accesorios
2️⃣ Accesorio

Representa un producto dentro del inventario.

Campo	Tipo	Descripción
marca	String	Marca del accesorio
modelo	String	Modelo del accesorio
precio	u64	Precio del producto
en_stock	bool	Indica si está disponible
⚙️ Funciones del Smart Contract
🏪 Crear tienda

Crea una nueva tienda asociada al propietario.

crear_tienda(nombre)

Inicializa:

Nombre de la tienda

Propietario

Inventario vacío

La cuenta se crea usando PDA seeds:

[b"tienda", owner.key()]
➕ Agregar accesorio

Agrega un nuevo accesorio al inventario.

agregar_accesorio(
    marca,
    modelo,
    precio,
    en_stock
)

Ejemplo:

Marca: Logitech
Modelo: Mouse MX Master
Precio: 120
Stock: true
❌ Eliminar accesorio

Elimina un accesorio del inventario buscando por modelo.

eliminar_accesorio(modelo)

Si el accesorio no existe se genera el error:

AccesorioNoEncontrado
🔄 Cambiar disponibilidad

Cambia el estado del accesorio:

true → false
false → true
cambiar_disponibilidad(modelo)

Esto permite activar o desactivar productos sin eliminarlos.

📋 Ver accesorios

Muestra el inventario completo en los logs de Solana.

ver_accesorios()

Ejemplo de salida:

Listado de accesorios en la tienda 'Tech Store'

#1: Logitech Mouse MX Master | Precio: 120 | Stock: true
#2: Samsung Cable USB-C | Precio: 20 | Stock: false
🔐 Seguridad

Las operaciones que modifican el inventario requieren que:

owner == tienda.owner

Esto se valida mediante:

#[account(mut, has_one = owner)]

Por lo tanto:

✔ Solo el propietario puede modificar la tienda
✔ Otros usuarios solo pueden consultar

🧠 Manejo de errores

El contrato incluye un error personalizado:

AccesorioNoEncontrado

Se lanza cuando se intenta:

Eliminar un accesorio inexistente

Cambiar disponibilidad de un accesorio inexistente

📊 Ejemplo de inventario

Ejemplo de accesorios que puede almacenar la tienda:

Marca	Modelo	Precio	Stock
Logitech	Mouse MX Master	120	true
Apple	Cable Lightning	30	true
Samsung	Power Bank 10000mAh	50	false
HyperX	Audífonos Cloud II	90	true
🚀 Cómo ejecutar el proyecto
1️⃣ Instalar dependencias

Instalar Solana:

sh -c "$(curl -sSfL https://release.solana.com/stable/install)"

Instalar Anchor:

cargo install --git https://github.com/coral-xyz/anchor anchor-cli --locked
2️⃣ Compilar el programa
anchor build
3️⃣ Desplegar el contrato
anchor deploy
4️⃣ Ejecutar pruebas
anchor test
🏗 Arquitectura del programa
Usuario (Owner)
      │
      ▼
Smart Contract (Anchor)
      │
      ▼
Cuenta PDA (TiendaElectronica)
      │
      ▼
Inventario (Vec<Accesorio>)
📚 Conceptos de Solana utilizados

Accounts

PDA (Program Derived Address)

Serialization (AnchorSerialize)

Custom Errors

Program Logs (msg!)
