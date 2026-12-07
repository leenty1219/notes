---
title: "dictionaryPayload"
path: /documentation/pushkit/pkpushpayload/dictionarypayload
url: https://developer.apple.com/documentation/pushkit/pkpushpayload/dictionarypayload
kind: property
module: PushKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# dictionaryPayload

*Instance Property*

The contents of the received payload.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
var dictionaryPayload: [AnyHashable : Any] { get }
```

## Discussion

For VoIP pushes, the sender is free to specify any fields for the contained data as long as it is provided in a text-encodable JSON format.

## See Also

### Payload Data

- [`type`](type.md) — The type value indicating how to interpret the payload.
