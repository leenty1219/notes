---
title: "snapshot()"
path: /documentation/foundation/nskeyvaluesharedobservers/snapshot()
url: https://developer.apple.com/documentation/foundation/nskeyvaluesharedobservers/snapshot()
kind: method
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# snapshot()

*Instance Method*

A momentary snapshot of all observers added to the collection thus far, that can be assigned to an observable using `-[NSObject setSharedObservers:]`

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func snapshot() -> NSKeyValueSharedObserversSnapshot
```
