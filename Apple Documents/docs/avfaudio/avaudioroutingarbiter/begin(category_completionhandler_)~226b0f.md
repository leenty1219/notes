---
title: "begin(category:completionHandler:)"
path: /documentation/avfaudio/avaudioroutingarbiter/begin(category:completionhandler:)
url: https://developer.apple.com/documentation/avfaudio/avaudioroutingarbiter/begin(category:completionhandler:)
kind: method
module: AVFAudio
platforms: "macOS 11.0+"
---

# begin(category:completionHandler:)

*Instance Method*

Begins routing arbitration to take ownership of a nearby Bluetooth audio route.

**Availability:** macOS 11.0+

```swift
func begin(category: AVAudioRoutingArbiter.Category, completionHandler handler: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: macOS*

```swift
func begin(category: AVAudioRoutingArbiter.Category) async throws -> Bool
```
*Platforms: macOS*

## Parameters

- `category`: A category that describes how the app uses audio.
- `handler`: A completion handler the system calls asynchronously when the system completes audio routing arbitration. This closure takes the following parameters:

  - **defaultDeviceChanged**: A Boolean value that indicates whether the system switched the AirPods to the macOS device.
- **error**: An error object that indicates why the request failed, or [`nil`](../../objectivec/nil-227m0.md) if the request succeeded.

## Discussion

Call this method to tell the operating system to arbitrate with nearby Apple devices to take ownership of a supported Bluetooth audio device. When arbitration completes, the system calls the completion handler, passing a Boolean that indicates whether the audio device changed. In either case, begin using audio as normal.

## See Also

### Joining AirPods automatic switching

- [`AVAudioRoutingArbiter.Category`](category.md) — Categories that describe the general nature of your app’s audio use.
- [`leave()`](leave().md) — Stops an app’s participation in audio routing arbitration.
