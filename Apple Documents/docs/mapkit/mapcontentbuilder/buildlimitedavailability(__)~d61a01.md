---
title: "buildLimitedAvailability(_:)"
path: /documentation/mapkit/mapcontentbuilder/buildlimitedavailability(_:)
url: https://developer.apple.com/documentation/mapkit/mapcontentbuilder/buildlimitedavailability(_:)
kind: method
module: MapKit
platforms: "iOS 17.5+, iPadOS 17.5+, Mac Catalyst 17.5+, macOS 14.5+, tvOS 17.5+, visionOS 1.2+, watchOS 10.5+"
---

# buildLimitedAvailability(_:)

*Type Method*

Provides support for “if” statements with “available” macro clauses in multi-statement closures, producing conditional content for the “then” branch, such the conditionally-available branch.

**Availability:** iOS 17.5+, iPadOS 17.5+, Mac Catalyst 17.5+, macOS 14.5+, tvOS 17.5+, visionOS 1.2+, watchOS 10.5+

```swift
static func buildLimitedAvailability(_ content: any MapContent) -> some MapContent

```

## Parameters

- `content`: The map builder content the expression builder operates on.

## Return Value

Returns the conditional map content that meets the conditions the content builder expresses.

## See Also

### Conditionally building map content

- [`buildEither(first:)`](buildeither(first_)~ccb979.md) — Compares content in a multistatement closure, resulting in use of the conditional content if the first argument you provide evaluates to  true.
- [`buildEither(second:)`](buildeither(second_)~3dd8df.md) — Compares content in a multistatement closure, resulting in use of the conditional content if the second argument you provide evaluates to true.
- [`buildExpression(_:)`](buildexpression(__)~e4634c.md) — Builds an expression within the map content builder.
- [`buildIf(_:)`](buildif(__)~8a6c2e.md) — Compares content in a multistatement closure, that produces an optional view that’s visible if the argument you provide evaluates to true.
