---
title: "estimateMaximumDuration(completionHandler:)"
path: /documentation/avfoundation/avassetexportsession/estimatemaximumduration(completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/estimatemaximumduration(completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# estimateMaximumDuration(completionHandler:)

*Instance Method*

Starts estimating the maximum duration of the export while considering the asset, preset, and time range configuration of the export session.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
func estimateMaximumDuration(completionHandler handler: @escaping @Sendable (CMTime, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
var estimatedMaximumDuration: CMTime { get async throws }
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `handler`: A callback the system invokes when it finishes its estimation. It passes the callback the following parameters:

  - **`estimatedMaximumDuration`**: The system’s estimation of the maximum duration.
- **`error`**: An optional error object that indicates if an error occurred during processing.
