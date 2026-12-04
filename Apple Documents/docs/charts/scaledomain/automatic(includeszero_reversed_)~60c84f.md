---
title: "automatic(includesZero:reversed:)"
path: /documentation/charts/scaledomain/automatic(includeszero:reversed:)
url: https://developer.apple.com/documentation/charts/scaledomain/automatic(includeszero:reversed:)
kind: method
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# automatic(includesZero:reversed:)

*Type Method*

Creates a scale domain configuration that infers the scale domain from data.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func automatic(includesZero: Bool? = nil, reversed: Bool? = nil) -> AutomaticScaleDomain
```

## Parameters

- `includesZero`: Whether the scale domain should include zero (only applicable for numerical values).
- `reversed`: Whether the scale domain should be reversed (e.g., 100 … 0).
