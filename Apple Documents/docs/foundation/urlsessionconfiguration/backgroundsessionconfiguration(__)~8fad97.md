---
title: "backgroundSessionConfiguration(_:)"
path: /documentation/foundation/urlsessionconfiguration/backgroundsessionconfiguration(_:)
url: https://developer.apple.com/documentation/foundation/urlsessionconfiguration/backgroundsessionconfiguration(_:)
kind: method
module: Foundation
platforms: "iOS 7.0+ (deprecated 8.0), iPadOS 7.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# backgroundSessionConfiguration(_:)

*Type Method*

Returns a session configuration object that allows HTTP and HTTPS uploads or downloads to be performed in the background.

**Availability:** iOS 7.0+ (deprecated 8.0), iPadOS 7.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
class func backgroundSessionConfiguration(_ identifier: String) -> URLSessionConfiguration
```

## Parameters

- `identifier`: The unique identifier for the configuration object. This parameter must not be `nil` or an empty string.

## Return Value

A URL session configuration object that causes upload and download tasks to be performed by the system in a separate process.
