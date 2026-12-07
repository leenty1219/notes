---
title: "fetchCurrentDownloads(completionHandler:)"
path: /documentation/backgroundassets/badownloadmanager/fetchcurrentdownloads(completionhandler:)
url: https://developer.apple.com/documentation/backgroundassets/badownloadmanager/fetchcurrentdownloads(completionhandler:)
kind: method
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# fetchCurrentDownloads(completionHandler:)

*Instance Method*

Fetches the contents of the manager’s download queue.

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
func fetchCurrentDownloads(completionHandler: @escaping @Sendable ([BADownload], (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
var currentDownloads: [BADownload] { get async throws }
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `completionHandler`: The handler that processes the fetch results, which the system executes on an arbitrary queue.

## Discussion

The completion handler takes the following parameters:

- An array of scheduled and in-progress downloads.
- An error if a problems occurs, or `nil` if the method successfully fetches the current downloads.

## See Also

### Fetching in-progress downloads

- [`fetchCurrentDownloads()`](fetchcurrentdownloads().md)
