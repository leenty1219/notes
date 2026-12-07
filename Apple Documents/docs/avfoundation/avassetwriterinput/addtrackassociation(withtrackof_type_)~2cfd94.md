---
title: "addTrackAssociation(withTrackOf:type:)"
path: /documentation/avfoundation/avassetwriterinput/addtrackassociation(withtrackof:type:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/addtrackassociation(withtrackof:type:)
kind: method
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# addTrackAssociation(withTrackOf:type:)

*Instance Method*

Adds an association between input tracks.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
func addTrackAssociation(withTrackOf input: AVAssetWriterInput, type trackAssociationType: String)
```

## Parameters

- `input`: The input that contains the track to associate with this input’s track.
- `trackAssociationType`: The type of track association to add.

## Discussion

The system raises an error if the association type requires tracks of a media type that doesn’t match the input’s type, or if the output file type doesn’t support track associations.

You can’t add track associations after writing starts.

## See Also

### Configuring track associations

- [`canAddTrackAssociation(withTrackOf:type:)`](canaddtrackassociation(withtrackof_type_)~1aac8d.md) — Determines whether it’s valid to associate another input’s track with this input’s track.
