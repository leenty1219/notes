---
title: "NSExtensionRequestHandling"
path: /documentation/foundation/nsextensionrequesthandling
url: https://developer.apple.com/documentation/foundation/nsextensionrequesthandling
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSExtensionRequestHandling

*Protocol*

The interface an app extension uses to respond to a request from a host app.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol NSExtensionRequestHandling : NSObjectProtocol
```

## Overview

The [`NSExtensionRequestHandling`](nsextensionrequesthandling.md) protocol provides a life cycle hook into an app extension. An extension’s principal object can implement this protocol and use [`beginRequest(with:)`](nsextensionrequesthandling/beginrequest(with_)~cdab30.md) to keep track of the request from a host app.

## Topics

### Preparing for a request

- [`beginRequest(with:)`](nsextensionrequesthandling/beginrequest(with_)~cdab30.md) — Tells the extension to prepare for a host app’s request.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Extension Support

- [`NSExtensionContext`](nsextensioncontext.md) — The host app context from which an app extension is invoked.
