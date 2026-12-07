---
title: "buildIf(_:)"
path: /documentation/charts/chartcontentbuilder/buildif(_:)
url: https://developer.apple.com/documentation/charts/chartcontentbuilder/buildif(_:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# buildIf(_:)

*Type Method*

Builds a partial result that’s conditionally present.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func buildIf<T>(_ content: T?) -> T? where T : ChartContent
```

## Parameters

- `content`: The content to use if the condition is `true`.

## Discussion

This method provides support for `if` statements. It produces optional chart content that is visible only when the condition evaluates to `true`.

## See Also

### Building conditionally

- [`buildEither(first:)`](buildeither(first_)~ccb979.md) — Builds a partial result from a condition that’s true.
- [`buildEither(second:)`](buildeither(second_)~3dd8df.md) — Builds a partial result from a condition that’s false.
