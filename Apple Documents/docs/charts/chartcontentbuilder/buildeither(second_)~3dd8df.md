---
title: "buildEither(second:)"
path: /documentation/charts/chartcontentbuilder/buildeither(second:)
url: https://developer.apple.com/documentation/charts/chartcontentbuilder/buildeither(second:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# buildEither(second:)

*Type Method*

Builds a partial result from a condition that’s false.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func buildEither<T1, T2>(second: T2) -> BuilderConditional<T1, T2> where T1 : ChartContent, T2 : ChartContent
```

## Parameters

- `second`: The content to use if the condition is `false`.

## Discussion

This method provides support for `if` statements with an `else` clause and `switch` statements. It produces optional chart content that is visible when the condition evaluates to `false`.

## See Also

### Building conditionally

- [`buildIf(_:)`](buildif(__)~8a6c2e.md) — Builds a partial result that’s conditionally present.
- [`buildEither(first:)`](buildeither(first_)~ccb979.md) — Builds a partial result from a condition that’s true.
