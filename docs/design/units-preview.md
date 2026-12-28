# Exact quantities preview

This Rust prototype is a candidate library API only. It does not add ViLok
syntax or change the parser, runner, or permission model.

Quantities keep an exact bounded decimal and a unit. The prototype supports
length (millimetre through kilometre), area (square centimetre through square
kilometre), mass (gram, kilogram, tonne), volume (millilitre, litre, cubic
centimetre, cubic metre), duration (millisecond, second, minute, hour), and
temperature (Celsius, Fahrenheit, Kelvin). Unknown unit words and conversions
between different dimensions are errors.

Length, area, mass, and volume conversions use exact powers of ten. Duration
conversions use exact integer factors; a conversion such as one second to
minutes is refused because it has no finite exact decimal result. Temperature
conversion goes through Celsius and applies the Fahrenheit and Kelvin offsets.
If an affine conversion cannot be represented within the prototype's
12-decimal-place bound, it returns an error instead of rounding. No operation
silently changes precision.

Addition and subtraction first convert the right quantity to the left
quantity's unit. Absolute temperatures cannot be added or subtracted by these
operations; defining temperature differences is left for review. Multiplying
two lengths produces square metres. Other derived dimensions are not guessed.

The integration tests use a kitchen-volume example (2 litres plus 500
millilitres is 2.5 litres) and exact temperature conversions (20 Celsius is
68 Fahrenheit; 32 Fahrenheit is 273.15 Kelvin). Values are synthetic and
remain in memory. No dependency or host capability is added.
