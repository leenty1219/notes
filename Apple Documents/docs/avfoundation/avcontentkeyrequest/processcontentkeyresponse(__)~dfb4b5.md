---
title: "processContentKeyResponse(_:)"
path: /documentation/avfoundation/avcontentkeyrequest/processcontentkeyresponse(_:)
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyrequest/processcontentkeyresponse(_:)
kind: method
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# processContentKeyResponse(_:)

*Instance Method*

Sends the specified content key response to the receiver for processing.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
func processContentKeyResponse(_ keyResponse: AVContentKeyResponse)
```

## Parameters

- `keyResponse`: An [`AVContentKeyResponse`](../avcontentkeyresponse.md) object carrying a response to a content key request.

## Discussion

After receiving a content key request and calling [`makeStreamingContentKeyRequestData(forApp:contentIdentifier:options:completionHandler:)`](makestreamingcontentkeyrequestdata(forapp_contentidentifier_options_completionhandler_)~7eec48.md) on that request, you must obtain a response to the request in accordance with the protocol used by the entity that controls the use of the media data. Use this method to provide the content key response, to make protected content available for processing.

## See Also

### Responding to the content key request

- [`processContentKeyResponseError(_:)`](processcontentkeyresponseerror(__)~8398ea.md) — Tells the receiver that the app was unable to obtain a content key response.
- [`respondByRequestingPersistableContentKeyRequest()`](respondbyrequestingpersistablecontentkeyrequest().md) — Tells the receiver that the app requires a persistable content key request object for processing. *(deprecated)*
