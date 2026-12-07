---
title: "Units and Measurement"
path: /documentation/foundation/units-and-measurement
url: https://developer.apple.com/documentation/foundation/units-and-measurement
kind: collectionGroup
module: Foundation
---

# Units and Measurement

*API Collection*

Label numeric quantities with physical dimensions to allow locale-aware formatting and conversion between related units.

## Topics

### Essentials

- [`Measurement`](measurement.md) — A numeric quantity labeled with a unit of measure, with support for unit conversion and unit-aware calculations.
- [`NSMeasurement`](nsmeasurement.md) — A numeric quantity labeled with a unit of measure, with support for unit conversion and unit-aware calculations.
- [`Unit`](unit.md) — An abstract class representing a unit of measure.
- [`Dimension`](dimension.md) — An abstract class representing a dimensional unit of measure.

### Conversion

- [`UnitConverter`](unitconverter.md) — An abstract class that provides a description of how to convert a unit to and from the base unit of its dimension.
- [`UnitConverterLinear`](unitconverterlinear.md) — A description of how to convert between units using a linear equation.

### Physical Dimension

- [`UnitArea`](unitarea.md) — A unit of measure for area.
- [`UnitLength`](unitlength.md) — A unit of measure for length.
- [`UnitVolume`](unitvolume.md) — A unit of measure for volume.
- [`UnitAngle`](unitangle.md) — A unit of measure for planar angle and rotation.

### Mass, Weight, and Force

- [`UnitMass`](unitmass.md) — A unit of measure for mass.
- [`UnitPressure`](unitpressure.md) — A unit of measure for pressure.

### Time and Motion

- [`UnitAcceleration`](unitacceleration.md) — A unit of measure for acceleration.
- [`UnitDuration`](unitduration.md) — A unit of measure for a duration of time.
- [`UnitFrequency`](unitfrequency.md) — A unit of measure for frequency.
- [`UnitSpeed`](unitspeed.md) — A unit of measure for speed.

### Energy, Heat, and Light

- [`UnitEnergy`](unitenergy.md) — A unit of measure for energy.
- [`UnitPower`](unitpower.md) — A unit of measure for power.
- [`UnitTemperature`](unittemperature.md) — A unit of measure for temperature.
- [`UnitIlluminance`](unitilluminance.md) — A unit of measure for illuminance.

### Electricity

- [`UnitElectricCharge`](unitelectriccharge.md) — A unit of measure for electric charge.
- [`UnitElectricCurrent`](unitelectriccurrent.md) — A unit of measure for electric current.
- [`UnitElectricPotentialDifference`](unitelectricpotentialdifference.md) — A unit of measure for electric potential difference.
- [`UnitElectricResistance`](unitelectricresistance.md) — A unit of measure for electric resistance.

### Concentration and Dispersion

- [`UnitConcentrationMass`](unitconcentrationmass.md) — A unit of measure for concentration of mass.
- [`UnitDispersion`](unitdispersion.md) — A unit of measure for specific quantities of dispersion.

### Fuel Efficiency

- [`UnitFuelEfficiency`](unitfuelefficiency.md) — A unit of measure for fuel efficiency.

### Data Storage

- [`UnitInformationStorage`](unitinformationstorage.md) — A unit of measure for quantities of information.

### Formatting Measurements

- [`MeasurementFormatUnitUsage`](measurementformatunitusage.md) — A type that provides the generalized usage for a formatted measurement.

## See Also

### Fundamentals

- [Numbers, Data, and Basic Values](numbers-data-and-basic-values.md) — Work with primitive values and other fundamental types used throughout Cocoa.
- [Strings and Text](strings-and-text.md) — Create and process strings of Unicode characters, use regular expressions to find patterns, and perform natural language analysis of text.
- [Collections](collections.md) — Use arrays, dictionaries, sets, and specialized collections to store and iterate groups of objects or values.
- [Dates and Times](dates-and-times.md) — Compare dates and times, and perform calendar and time zone calculations.
- [Data Formatting](data-formatting.md) — Convert numbers, dates, measurements, and other values to and from locale-aware string representations.
- [Filters and Sorting](filters-and-sorting.md) — Use predicates, expressions, and sort descriptors to examine elements in collections and other services.
