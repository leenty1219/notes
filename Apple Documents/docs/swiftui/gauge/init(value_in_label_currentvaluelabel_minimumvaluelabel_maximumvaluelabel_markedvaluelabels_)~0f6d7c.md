---
title: "init(value:in:label:currentValueLabel:minimumValueLabel:maximumValueLabel:markedValueLabels:)"
path: /documentation/swiftui/gauge/init(value:in:label:currentvaluelabel:minimumvaluelabel:maximumvaluelabel:markedvaluelabels:)
url: https://developer.apple.com/documentation/swiftui/gauge/init(value:in:label:currentvaluelabel:minimumvaluelabel:maximumvaluelabel:markedvaluelabels:)
kind: init
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# init(value:in:label:currentValueLabel:minimumValueLabel:maximumValueLabel:markedValueLabels:)

*Initializer*

Creates a gauge representing a value within a range.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
nonisolated init<V>(value: V, in bounds: ClosedRange<V> = 0...1, @ContentBuilder label: () -> Label, @ContentBuilder currentValueLabel: () -> CurrentValueLabel, @ContentBuilder minimumValueLabel: () -> BoundsLabel, @ContentBuilder maximumValueLabel: () -> BoundsLabel, @ContentBuilder markedValueLabels: () -> MarkedValueLabels) where V : BinaryFloatingPoint
```

## Parameters

- `value`: The value to show in the gauge.
- `bounds`: The range of the valid values. Defaults to `0...1`.
- `label`: A view that describes the purpose of the gauge.
- `currentValueLabel`: A view that describes the current value of the gauge.
- `minimumValueLabel`: A view that describes the lower bounds of the gauge.
- `maximumValueLabel`: A view that describes the upper bounds of the gauge.
- `markedValueLabels`: A content builder containing tagged views. each of which describes a particular value of the gauge. The method ignores this parameter.

## See Also

### Creating a gauge

- [`init(value:in:label:)`](init(value_in_label_)~599a5f.md) — Creates a gauge showing a value within a range and describes the gauge’s purpose and current value.
- [`init(value:in:label:currentValueLabel:)`](init(value_in_label_currentvaluelabel_)~100d64.md) — Creates a gauge showing a value within a range and that describes the gauge’s purpose and current value.
- [`init(value:in:label:currentValueLabel:markedValueLabels:)`](init(value_in_label_currentvaluelabel_markedvaluelabels_)~1902d7.md) — Creates a gauge representing a value within a range.
- [`init(value:in:label:currentValueLabel:minimumValueLabel:maximumValueLabel:)`](init(value_in_label_currentvaluelabel_minimumvaluelabel_maximumvaluelabel_)~c4031f.md) — Creates a gauge showing a value within a range and describes the gauge’s current, minimum, and maximum values.
