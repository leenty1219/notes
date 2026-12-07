---
title: "merge(with:)"
path: /documentation/combine/publishers/mergemany/merge(with:)
url: https://developer.apple.com/documentation/combine/publishers/mergemany/merge(with:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# merge(with:)

*Instance Method*

Combines elements from this publisher with those from another publisher of the same type, delivering an interleaved sequence of elements.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func merge(with other: Upstream) -> Publishers.MergeMany<Upstream>
```

## Parameters

- `other`: Another publisher of this publisher’s type.

## Return Value

A publisher that emits an event when either upstream publisher emits an event.
