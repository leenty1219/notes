---
title: "makeDataReady(completionHandler:)"
path: /documentation/avfoundation/avsamplebuffergeneratorbatch/makedataready(completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffergeneratorbatch/makedataready(completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# makeDataReady(completionHandler:)

*Instance Method*

Loads sample data asynchronously for all sample buffers within a batch.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func makeDataReady(completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func makeDataReady() async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `completionHandler`: A callback the system invokes once when all sample buffers in the batch are data-ready, or when an error occurs.

## Discussion

Calling this method more than once on a batch generates an exception.
