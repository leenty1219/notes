---
title: "canAddTrackAssociation(withTrackOf:type:)"
path: /documentation/avfoundation/avassetwriterinput/canaddtrackassociation(withtrackof:type:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/canaddtrackassociation(withtrackof:type:)
kind: method
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# canAddTrackAssociation(withTrackOf:type:)

*Instance Method*

Determines whether it’s valid to associate another input’s track with this input’s track.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
func canAddTrackAssociation(withTrackOf input: AVAssetWriterInput, type trackAssociationType: String) -> Bool
```

## Parameters

- `input`: An asset writer input that contains the track to associate.
- `trackAssociationType`: The type of track association to test.

## Return Value

[`true`](../../swift/true.md) if the system can make the association between tracks; otherwise, [`false`](../../swift/false.md).

## Discussion

This method returns [`false`](../../swift/false.md) if the association type requires tracks of a media type that doesn’t match the input’s type, or if the output file type doesn’t support track associations.

## See Also

### Configuring track associations

- [`addTrackAssociation(withTrackOf:type:)`](addtrackassociation(withtrackof_type_)~2cfd94.md) — Adds an association between input tracks.
