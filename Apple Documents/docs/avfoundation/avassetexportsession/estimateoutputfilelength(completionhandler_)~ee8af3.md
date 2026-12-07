---
title: "estimateOutputFileLength(completionHandler:)"
path: /documentation/avfoundation/avassetexportsession/estimateoutputfilelength(completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/estimateoutputfilelength(completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# estimateOutputFileLength(completionHandler:)

*Instance Method*

Starts estimating the output file length of the export while considering the asset, preset, and time range configuration of the export session.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
func estimateOutputFileLength(completionHandler handler: @escaping @Sendable (Int64, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
var estimatedOutputFileLengthInBytes: Int64 { get async throws }
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `handler`: A callback the system invokes when it finishes its estimation. It passes the callback the following parameters:

  - **`estimatedOutputFileLength`**: The system’s estimation of the output file length.
- **`error`**: An error object if the request fails; otherwise, `nil`.
