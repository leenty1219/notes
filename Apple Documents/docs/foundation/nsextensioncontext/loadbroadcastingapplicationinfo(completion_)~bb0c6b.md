---
title: "loadBroadcastingApplicationInfo(completion:)"
path: /documentation/foundation/nsextensioncontext/loadbroadcastingapplicationinfo(completion:)
url: https://developer.apple.com/documentation/foundation/nsextensioncontext/loadbroadcastingapplicationinfo(completion:)
kind: method
module: Foundation
platforms: "iOS 10.0+ (deprecated 27.0), iPadOS 10.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 11.0+ (deprecated 27.0), tvOS 10.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# loadBroadcastingApplicationInfo(completion:)

*Instance Method*

**Availability:** iOS 10.0+ (deprecated 27.0), iPadOS 10.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 11.0+ (deprecated 27.0), tvOS 10.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func loadBroadcastingApplicationInfo(completion handler: @escaping @Sendable (String, String, UIImage?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
func loadBroadcastingApplicationInfo() async -> (String, String, UIImage?)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
func loadBroadcastingApplicationInfo(completion handler: @escaping @Sendable (String, String, NSImage?) -> Void)
```
*Platforms: macOS*

```swift
func loadBroadcastingApplicationInfo() async -> (String, String, NSImage?)
```
*Platforms: macOS*

## Discussion

## See Also

### Supporting broadcasting

- [`completeRequest(withBroadcast:setupInfo:)`](completerequest(withbroadcast_setupinfo_)~75a9cb.md) *(deprecated)*
