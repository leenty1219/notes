---
title: "processContentKeyResponseError(_:)"
path: /documentation/avfoundation/avcontentkeyrequest/processcontentkeyresponseerror(_:)
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyrequest/processcontentkeyresponseerror(_:)
kind: method
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# processContentKeyResponseError(_:)

*Instance Method*

Tells the receiver that the app was unable to obtain a content key response.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
func processContentKeyResponseError(_ error: any Error)
```

## Parameters

- `error`: An [`NSError`](../../foundation/nserror.md) that describes why the content key response failed.

## See Also

### Responding to the content key request

- [`processContentKeyResponse(_:)`](processcontentkeyresponse(__)~dfb4b5.md) — Sends the specified content key response to the receiver for processing.
- [`respondByRequestingPersistableContentKeyRequest()`](respondbyrequestingpersistablecontentkeyrequest().md) — Tells the receiver that the app requires a persistable content key request object for processing. *(deprecated)*
