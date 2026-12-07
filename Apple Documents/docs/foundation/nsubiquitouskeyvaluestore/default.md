---
title: "default"
path: /documentation/foundation/nsubiquitouskeyvaluestore/default
url: https://developer.apple.com/documentation/foundation/nsubiquitouskeyvaluestore/default
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+"
---

# default

*Type Property*

The shared iCloud key-value store object.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 9.0+

```swift
class var `default`: NSUbiquitousKeyValueStore { get }
```

## Discussion

Use this object to access the shared iCloud key-value store tied to your app and the current person. You must use this object to get and set stored values.
