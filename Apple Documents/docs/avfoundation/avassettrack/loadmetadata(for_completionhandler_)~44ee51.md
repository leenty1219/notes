---
title: "loadMetadata(for:completionHandler:)"
path: /documentation/avfoundation/avassettrack/loadmetadata(for:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avassettrack/loadmetadata(for:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# loadMetadata(for:completionHandler:)

*Instance Method*

Loads metadata items that a track contains for the specified format.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func loadMetadata(for format: AVMetadataFormat, completionHandler: @escaping @Sendable ([AVMetadataItem]?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func loadMetadata(for format: AVMetadataFormat) async throws -> [AVMetadataItem]
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `format`: The format of the metadata items to load.
- `completionHandler`: A callback that the system invokes after it finishes the loading request. It passes the completion handler the following parameters:

  - **metadata**: The loaded metadata, or an empty array if no metadata items for the specified format exist. The value is `nil` if an error occurs.
- **error**: An error object if the request fails; otherwise, nil.

## See Also

### Loading metadata

- [`metadata`](../avpartialasyncproperty/metadata-6e14c.md) — An array of metadata items for all metadata identifiers that have a value.
- [`commonMetadata`](../avpartialasyncproperty/commonmetadata-73m58.md) — An array of metadata items for all common metadata keys that have a value.
- [`availableMetadataFormats`](../avpartialasyncproperty/availablemetadataformats-5p9xg.md) — An array of metadata formats available for the track.
