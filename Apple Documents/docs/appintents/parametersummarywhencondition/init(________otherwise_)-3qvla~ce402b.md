---
title: "init(_:_:_:_:otherwise:)"
path: /documentation/appintents/parametersummarywhencondition/init(_:_:_:_:otherwise:)-3qvla
url: https://developer.apple.com/documentation/appintents/parametersummarywhencondition/init(_:_:_:_:otherwise:)-3qvla
kind: init
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# init(_:_:_:_:otherwise:)

*Initializer*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
init<Value, Parameter>(_ keyPath: KeyPath<Intent, Parameter>, _ comparisonOperator: ComparableComparisonOperator, _ value: Value.ValueType, @ParameterSummaryBuilder<Intent> _ when: () -> WhenCondition, @ParameterSummaryBuilder<Intent> otherwise: () -> Otherwise) where Value : ExpressibleByNilLiteral, Value == Parameter.Value, Parameter : AnyIntentValue, Value.ValueType : Comparable
```

## See Also

### Creating a conditional statement

- [`init(_:_:_:otherwise:)`](init(______otherwise_)~1774c4.md)
- [`init(_:_:_:_:otherwise:)`](init(________otherwise_)-2aukt~eb6425.md)
- [`init(_:_:_:_:otherwise:)`](init(________otherwise_)-1u184~8d92ff.md)
- [`init(_:_:_:_:otherwise:)`](init(________otherwise_)-6edqt~6578f4.md)
- [`init(_:_:_:_:otherwise:)`](init(________otherwise_)-rfm5~63348e.md)
- [`init(_:identifier:_:_:otherwise:)`](init(__identifier_____otherwise_)-215ub~2c1102.md)
- [`init(_:identifier:_:_:otherwise:)`](init(__identifier_____otherwise_)-2yug9~525f9b.md)
- [`init(_:identifier:_:_:otherwise:)`](init(__identifier_____otherwise_)-3xth2~deac16.md)
- [`init(_:identifier:_:_:otherwise:)`](init(__identifier_____otherwise_)-4f45j~f14723.md)
- [`init(_:identifier:_:_:otherwise:)`](init(__identifier_____otherwise_)-5o5vc~fccd65.md)
- [`init(_:identifier:_:_:otherwise:)`](init(__identifier_____otherwise_)-7g15l~5cd560.md)
- [`init(_:identifier:_:_:otherwise:)`](init(__identifier_____otherwise_)-7tayy~b18940.md)
- [`init(_:identifier:_:_:otherwise:)`](init(__identifier_____otherwise_)-9qlh~cbaf30.md)
- [`init(widgetFamily:_:_:otherwise:)`](init(widgetfamily_____otherwise_)-3fujn~241dec.md)
- [`init(widgetFamily:_:_:otherwise:)`](init(widgetfamily_____otherwise_)-9l1to~86450d.md)
