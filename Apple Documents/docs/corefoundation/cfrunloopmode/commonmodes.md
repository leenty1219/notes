---
title: "commonModes"
path: /documentation/corefoundation/cfrunloopmode/commonmodes
url: https://developer.apple.com/documentation/corefoundation/cfrunloopmode/commonmodes
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# commonModes

*Type Property*

Objects added to a run loop using this value as the mode are monitored by all run loop modes that have been declared as a member of the set of “common” modes with [`CFRunLoopAddCommonMode(_:_:)`](../cfrunloopaddcommonmode(____)~7e6ca8.md).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static let commonModes: CFRunLoopMode!
```
