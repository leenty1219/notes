---
title: "Currencies"
path: /documentation/appintents/intentparameter-currencies
url: https://developer.apple.com/documentation/appintents/intentparameter-currencies
kind: collectionGroup
module: App Intents
---

# Currencies

*API Collection*

Configure the details for parameter variables that contain currency values.

## Topics

### Creating an intent parameter

- [`init(title:description:currencyCodes:inclusiveRange:requestValueDialog:inputConnectionBehavior:)`](intentparameter/init(title_description_currencycodes_inclusiverange_requestvaluedialog_inputconnectionbehavior_)~2d0550.md) — Creates an app intent parameter.
- [`init(title:description:currencyCodes:inclusiveRange:requestValueDialog:inputConnectionBehavior:optionsProvider:)`](intentparameter/init(title_description_currencycodes_inclusiverange_requestvaluedialog_inputconnectionbehavior_optionsprovider_)~12658e.md) — Creates an app intent parameter with a list of selectable options.
- [`init(title:description:currencyCodes:inclusiveRange:requestValueDialog:inputConnectionBehavior:optionsProvider:resolvers:)`](intentparameter/init(title_description_currencycodes_inclusiverange_requestvaluedialog_inputconnectionbehavior_optionsprovider_resolvers~7249cd.md) — Creates an app intent parameter with a list of selectable options that can convert the selected value.
- [`init(title:description:currencyCodes:inclusiveRange:requestValueDialog:inputConnectionBehavior:resolvers:)`](intentparameter/init(title_description_currencycodes_inclusiverange_requestvaluedialog_inputconnectionbehavior_resolvers_)~19f331.md) — Creates an app intent parameter that can convert the selected value.

### Accessing the configuration

- [`currencyCodes`](intentparameter/currencycodes.md)
- [`inclusiveRange`](intentparameter/inclusiverange-swift.property.md)
- [`IntentParameter.InclusiveRange`](intentparameter/inclusiverange-swift.typealias.md)

## See Also

### Creating an intent parameter for common framework types

- [Dates](intentparameter-date.md) — Configure the details for parameter variables that contain date values.
- [Date components](intentparameter-date-components.md) — Configure the details for parameter variables that contain date components.
- [Files](intentparameter-file.md) — Configure the details for parameter variables that contain files.
- [Payments](intentparameter-payments.md) — Configure the details for parameter variables that contain payment-related values.
- [People](intentparameter-person.md) — Configure the details for parameter variables that contain references to people.
- [Placemarks](intentparameter-placemark.md) — Configure the details for parameter variables that contain a geographic location.
- [Measurements](intentparameter-measurements.md) — Configure the details for parameter variables that contain, among others, temperature, mass, speed, energy, duration, length, and volume values.
