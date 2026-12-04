---
title: "init(offset:length:)"
path: /documentation/avfoundation/avsamplecursorstoragerange/init(offset:length:)
url: https://developer.apple.com/documentation/avfoundation/avsamplecursorstoragerange/init(offset:length:)
kind: init
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# init(offset:length:)

*Initializer*

Creates a storage range structure with offset and length values.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
init(offset: Int64, length: Int64)
```

## Parameters

- `offset`: The offset of the first byte of storage that a media sample or its chunk occupies.
- `length`: The number of storage bytes that a media sample or its chunk occupies.
