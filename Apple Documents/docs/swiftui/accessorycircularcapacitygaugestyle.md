---
title: "AccessoryCircularCapacityGaugeStyle"
path: /documentation/swiftui/accessorycircularcapacitygaugestyle
url: https://developer.apple.com/documentation/swiftui/accessorycircularcapacitygaugestyle
kind: struct
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# AccessoryCircularCapacityGaugeStyle

*Structure*

A gauge style that displays a closed ring that’s partially filled in to indicate the gauge’s current value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
@MainActor @preconcurrency struct AccessoryCircularCapacityGaugeStyle
```

## Overview

Use [`accessoryCircularCapacity`](gaugestyle/accessorycircularcapacity.md) to construct this style.

## Topics

### Creating the gauge style

- [`init()`](accessorycircularcapacitygaugestyle/init().md) — Creates an accessory circular capacity gauge style.

## Relationships

### Conforms To

- [`GaugeStyle`](gaugestyle.md) — Defines the implementation of all gauge instances within a view hierarchy.

## See Also

### Supporting types

- [`DefaultGaugeStyle`](defaultgaugestyle.md) — The default gauge view style in the current context of the view being styled.
- [`CircularGaugeStyle`](circulargaugestyle.md) — A gauge style that displays an open ring with a marker that appears at a point along the ring to indicate the gauge’s current value.
- [`AccessoryCircularGaugeStyle`](accessorycirculargaugestyle.md) — A gauge style that displays an open ring with a marker that appears at a point along the ring to indicate the gauge’s current value.
- [`LinearGaugeStyle`](lineargaugestyle.md) — A gauge style that displays a bar with a marker that appears at a point along the bar to indicate the gauge’s current value.
- [`LinearCapacityGaugeStyle`](linearcapacitygaugestyle.md) — A gauge style that displays bar that fills from leading to trailing edges as the gauge’s current value increases.
- [`AccessoryLinearGaugeStyle`](accessorylineargaugestyle.md) — A gauge style that displays bar with a marker that appears at a point along the bar to indicate the gauge’s current value.
- [`AccessoryLinearCapacityGaugeStyle`](accessorylinearcapacitygaugestyle.md) — A gauge style that displays bar that fills from leading to trailing edges as the gauge’s current value increases.
