---
title: "buildEither(first:)"
path: /documentation/charts/chartcontentbuilder/buildeither(first:)
url: https://developer.apple.com/documentation/charts/chartcontentbuilder/buildeither(first:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# buildEither(first:)

*Type Method*

Builds a partial result from a condition that’s true.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func buildEither<T1, T2>(first: T1) -> BuilderConditional<T1, T2> where T1 : ChartContent, T2 : ChartContent
```

## Parameters

- `first`: The content to use if the condition is `true`.

## Discussion

This method provides support for `if` statements with an `else` clause and `switch` statements. It produces optional chart content that is visible when the condition evaluates to `true`.

## See Also

### Building conditionally

- [`buildIf(_:)`](buildif(__)~8a6c2e.md) — Builds a partial result that’s conditionally present.
- [`buildEither(second:)`](buildeither(second_)~3dd8df.md) — Builds a partial result from a condition that’s false.
