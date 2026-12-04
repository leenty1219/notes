---
title: "filter(runBoundaries:)"
path: /documentation/foundation/attributecontainer/filter(runboundaries:)
url: https://developer.apple.com/documentation/foundation/attributecontainer/filter(runboundaries:)
kind: method
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# filter(runBoundaries:)

*Instance Method*

Returns a copy of the attribute container with only attributes that have the provided run boundaries.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func filter(runBoundaries: AttributedString.AttributeRunBoundaries?) -> AttributeContainer
```

## Parameters

- `runBoundaries`: The required `runBoundaries` value of the filtered attributes. If `nil` is provided, only attributes not bound to any specific boundary will be returned.

## Return Value

A copy of the attribute container with only attributes whose `runBoundaries` property matches the provided value.
