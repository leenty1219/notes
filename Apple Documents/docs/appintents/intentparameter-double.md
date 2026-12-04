---
title: "Doubles"
path: /documentation/appintents/intentparameter-double
url: https://developer.apple.com/documentation/appintents/intentparameter-double
kind: collectionGroup
module: App Intents
---

# Doubles

*API Collection*

Configure the details for parameter variables that contain floating-point values.

## Topics

### Creating an intent parameter

- [`init(title:description:controlStyle:inclusiveRange:requestValueDialog:inputConnectionBehavior:optionsProvider:)`](intentparameter/init(title_description_controlstyle_inclusiverange_requestvaluedialog_inputconnectionbehavior_optionsprovider_)-3la41~9edf6b.md) — Creates an app intent parameter with a list of selectable options.
- [`init(title:description:controlStyle:inclusiveRange:requestValueDialog:inputConnectionBehavior:optionsProvider:resolvers:)`](intentparameter/init(title_description_controlstyle_inclusiverange_requestvaluedialog_inputconnectionbehavior_optionsprovider_resolvers_~9160b9.md) — Creates an app intent parameter with a list of selectable options that can convert the selected value.
- [`init(title:description:default:controlStyle:inclusiveRange:requestValueDialog:inputConnectionBehavior:)`](intentparameter/init(title_description_default_controlstyle_inclusiverange_requestvaluedialog_inputconnectionbehavior_)-4mc52~53e356.md) — Creates an app intent parameter.
- [`init(title:description:default:controlStyle:inclusiveRange:requestValueDialog:inputConnectionBehavior:resolvers:)`](intentparameter/init(title_description_default_controlstyle_inclusiverange_requestvaluedialog_inputconnectionbehavior_resolvers_)-9yclx~b7d0c2.md) — Creates an app intent parameter that can convert the selected value.
- [`IntentParameter.InclusiveRange`](intentparameter/inclusiverange-swift.typealias.md)

### Accessing the control style

- [`controlStyle`](intentparameter/controlstyle-5ryd1.md)
- [`IntentParameter.DoubleControlStyle`](intentparameter/doublecontrolstyle.md) — An enum that describes the control style of a Double parameter.

## See Also

### Creating an intent parameter for primitive types

- [Integers](intentparameter-int.md) — Configure the details for parameter variables that contain integers.
- [Booleans](intentparameter-boolean.md) — Configure the details for parameter variables that contain Boolean values.
- [Strings](intentparameter-string.md) — Configure the details for parameter variables that contain strings or attributed strings.
- [URLs](intentparameter-url.md) — Configure the details for parameter variables that contain URLs.
