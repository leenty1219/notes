---
title: "isEqual(to:)"
path: /documentation/foundation/nsindexset/isequal(to:)
url: https://developer.apple.com/documentation/foundation/nsindexset/isequal(to:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isEqual(to:)

*Instance Method*

Indicates whether the indexes in the receiving index set are the same indexes contained in another index set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isEqual(to indexSet: IndexSet) -> Bool
```

## Parameters

- `indexSet`: Index set being inquired about.

## Return Value

[`true`](../../swift/true.md) when the indexes in the receiving index set are the same indexes `indexSet` contains, [`false`](../../swift/false.md) otherwise.
