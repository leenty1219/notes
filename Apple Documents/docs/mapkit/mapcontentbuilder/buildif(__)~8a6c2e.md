---
title: "buildIf(_:)"
path: /documentation/mapkit/mapcontentbuilder/buildif(_:)
url: https://developer.apple.com/documentation/mapkit/mapcontentbuilder/buildif(_:)
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# buildIf(_:)

*Type Method*

Compares content in a multistatement closure, that produces an optional view that’s visible if the argument you provide evaluates to true.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
static func buildIf<Content>(_ content: Content?) -> Content? where Content : MapContent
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
- [`buildLimitedAvailability(_:)`](buildlimitedavailability(__)~d61a01.md) — Provides support for “if” statements with “available” macro clauses in multi-statement closures, producing conditional content for the “then” branch, such the conditionally-available branch.
