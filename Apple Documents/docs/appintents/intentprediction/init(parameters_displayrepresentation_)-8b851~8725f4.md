---
title: "init(parameters:displayRepresentation:)"
path: /documentation/appintents/intentprediction/init(parameters:displayrepresentation:)-8b851
url: https://developer.apple.com/documentation/appintents/intentprediction/init(parameters:displayrepresentation:)-8b851
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(parameters:displayRepresentation:)

*Initializer*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init<V0, V1, V2, P0, P1, P2, K0, K1, K2>(parameters: T, displayRepresentation: @escaping (V0, V1, V2) -> DisplayRepresentation) where T == (K0, K1, K2), V0 : _IntentValue, V0 : Sendable, V1 : _IntentValue, V1 : Sendable, V2 : _IntentValue, V2 : Sendable, P0 : IntentParameter<V0>, P1 : IntentParameter<V1>, P2 : IntentParameter<V2>, K0 : KeyPath<Intent, P0>, K1 : KeyPath<Intent, P1>, K2 : KeyPath<Intent, P2>
```

## See Also

### Creating a prediction

- [`init(displayRepresentation:)`](init(displayrepresentation_)~5c85fa.md)
- [`init(parameters:displayRepresentation:)`](init(parameters_displayrepresentation_)-1zdkp~092a73.md)
- [`init(parameters:displayRepresentation:)`](init(parameters_displayrepresentation_)-2ct6i~294c18.md)
- [`init(parameters:displayRepresentation:)`](init(parameters_displayrepresentation_)-2lf5t~894a7e.md)
- [`init(parameters:displayRepresentation:)`](init(parameters_displayrepresentation_)-2lf5t~894a7e.md)
- [`init(parameters:displayRepresentation:)`](init(parameters_displayrepresentation_)-39wfu~de544b.md)
- [`init(parameters:displayRepresentation:)`](init(parameters_displayrepresentation_)-3wlt7~9f1d15.md)
- [`init(parameters:displayRepresentation:)`](init(parameters_displayrepresentation_)-5f3e3~60f923.md)
- [`init(parameters:displayRepresentation:)`](init(parameters_displayrepresentation_)-620xt~fdc667.md)
- [`init(parameters:displayRepresentation:)`](init(parameters_displayrepresentation_)-6i80a~84d7a5.md)
- [`init(parameters:displayRepresentation:)`](init(parameters_displayrepresentation_)-781f1~b7191e.md)
- [`init(parameters:displayRepresentation:)`](init(parameters_displayrepresentation_)-9ibp3~62cbbd.md)
- [`init(parameters:displayRepresentation:)`](init(parameters_displayrepresentation_)-alik~a642e3.md)
