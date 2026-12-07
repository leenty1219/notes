---
title: "exportAsynchronously(completionHandler:)"
path: /documentation/avfoundation/avassetexportsession/exportasynchronously(completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/exportasynchronously(completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 18.0), iPadOS 4.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.7+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0)"
---

# exportAsynchronously(completionHandler:)

*Instance Method*

Starts the asynchronous execution of an export session.

**Availability:** iOS 4.0+ (deprecated 18.0), iPadOS 4.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.7+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0)

```swift
func exportAsynchronously(completionHandler handler: @escaping @Sendable () -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
func export() async
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `handler`: A callback the system invokes when it finishes successfully, or in the event of writing failure.
