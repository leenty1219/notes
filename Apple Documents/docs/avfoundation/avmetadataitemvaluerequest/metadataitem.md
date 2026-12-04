---
title: "metadataItem"
path: /documentation/avfoundation/avmetadataitemvaluerequest/metadataitem
url: https://developer.apple.com/documentation/avfoundation/avmetadataitemvaluerequest/metadataitem
kind: property
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# metadataItem

*Instance Property*

The metadata item to request a value for.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
weak var metadataItem: AVMetadataItem? { get }
```

## See Also

### Handling the response

- [`respond(value:)`](respond(value_)~28d3b5.md) — Returns the metadata item’s value.
- [`respond(error:)`](respond(error_)~8b46c8.md) — Returns an error when the system fails to load the value.
