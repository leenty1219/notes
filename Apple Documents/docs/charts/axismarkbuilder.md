---
title: "AxisMarkBuilder"
path: /documentation/charts/axismarkbuilder
url: https://developer.apple.com/documentation/charts/axismarkbuilder
kind: struct
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AxisMarkBuilder

*Structure*

A result builder that constructs axis marks and overrides default marks.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@resultBuilder struct AxisMarkBuilder
```

## Topics

### Type Methods

- [`buildBlock()`](axismarkbuilder/buildblock().md)
- [`buildBlock(_:)`](axismarkbuilder/buildblock(__)-5kk19~711ca8.md) — Builds a result from a single component.
- [`buildBlock(_:)`](axismarkbuilder/buildblock(__)-97cxo~e4b432.md) — Builds a result from multiple components.
- [`buildEither(first:)`](axismarkbuilder/buildeither(first_)~ccb979.md) — Provides support for “if-else” statements in multi-statement closures, producing conditional content for the “then” branch.
- [`buildEither(second:)`](axismarkbuilder/buildeither(second_)~3dd8df.md) — Provides support for “if-else” statements in multi-statement closures, producing conditional content for the “else” branch.
- [`buildExpression(_:)`](axismarkbuilder/buildexpression(__)~e4634c.md)
- [`buildIf(_:)`](axismarkbuilder/buildif(__)~8a6c2e.md) — Provides support for “if” statements in multi-statement closures, producing an optional axis content that is visible only when the condition evaluates to `true`.
- [`buildLimitedAvailability(_:)`](axismarkbuilder/buildlimitedavailability(__)~d61a01.md) — Provides support for “if” statements with `#available()` clauses in multi-statement closures, producing conditional content for the “then” branch, i.e. the conditionally-available branch.

## See Also

### Axis marks

- [`AxisMark`](axismark.md) — A type that serves as the basic building block for the elements of an axis.
- [`AxisTick`](axistick.md) — A mark that a chart draws on an axis to indicate a reference point along that axis.
- [`AxisGridLine`](axisgridline.md) — A line that a chart draws across its plot area to indicate a reference point along a particular axis.
- [`AxisValueLabel`](axisvaluelabel.md) — A label that describes the value for an axis mark.
- [`AxisValue`](axisvalue.md) — A value for an axis mark.
- [`AnyAxisMark`](anyaxismark.md) — A type-erased axis mark.
