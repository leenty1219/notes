---
title: "respond(value:)"
path: /documentation/avfoundation/avmetadataitemvaluerequest/respond(value:)
url: https://developer.apple.com/documentation/avfoundation/avmetadataitemvaluerequest/respond(value:)
kind: method
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# respond(value:)

*Instance Method*

Returns the metadata item’s value.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func respond(value: any NSCopying & NSObjectProtocol)
```

## Parameters

- `value`: The value to return for the request.

## Discussion

You call this method to return the metadata item’s value.

## See Also

### Handling the response

- [`respond(error:)`](respond(error_)~8b46c8.md) — Returns an error when the system fails to load the value.
- [`metadataItem`](metadataitem.md) — The metadata item to request a value for.
