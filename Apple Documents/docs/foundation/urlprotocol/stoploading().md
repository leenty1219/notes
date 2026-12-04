---
title: "stopLoading()"
path: /documentation/foundation/urlprotocol/stoploading()
url: https://developer.apple.com/documentation/foundation/urlprotocol/stoploading()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# stopLoading()

*Instance Method*

Stops protocol-specific loading of the request.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func stopLoading()
```

## Discussion

When this method is called, the subclass implementation should stop loading a request. This could be in response to a cancel operation, so protocol implementations must be able to handle this call while a load is in progress. When your protocol receives a call to this method, it should also stop sending notifications to the client.

Subclasses must implement this method.

## See Also

### Starting and stopping downloads

- [`startLoading()`](startloading().md) — Starts protocol-specific loading of the request.
