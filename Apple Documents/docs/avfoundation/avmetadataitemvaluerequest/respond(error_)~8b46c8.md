---
title: "respond(error:)"
path: /documentation/avfoundation/avmetadataitemvaluerequest/respond(error:)
url: https://developer.apple.com/documentation/avfoundation/avmetadataitemvaluerequest/respond(error:)
kind: method
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# respond(error:)

*Instance Method*

Returns an error when the system fails to load the value.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func respond(error: any Error)
```

## Parameters

- `error`: The error to return for the request.

## See Also

### Handling the response

- [`respond(value:)`](respond(value_)~28d3b5.md) — Returns the metadata item’s value.
- [`metadataItem`](metadataitem.md) — The metadata item to request a value for.
