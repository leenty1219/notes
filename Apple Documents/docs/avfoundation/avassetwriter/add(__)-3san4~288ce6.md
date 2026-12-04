---
title: "add(_:)"
path: /documentation/avfoundation/avassetwriter/add(_:)-3san4
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/add(_:)-3san4
kind: method
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# add(_:)

*Instance Method*

Adds an input group to an asset writer.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
func add(_ inputGroup: AVAssetWriterInputGroup)
```

## Parameters

- `inputGroup`: A compatible asset writer input group to add.

## Discussion

An asset writer marks tracks associated with grouped inputs as mutually exclusive to each other for playback or other processing, if the output container format supports mutually exclusive relationships among tracks.

When you add an input group to an asset writer, the system sets the value of the default input’s [`marksOutputTrackAsEnabled`](../avassetwriterinput/marksoutputtrackasenabled.md) property to [`true`](../../swift/true.md) and sets the values of the group’s other inputs to [`false`](../../swift/false.md).

You can’t add input groups after writing starts.

## See Also

### Configuring input groups

- [`inputGroups`](inputgroups.md) — The input groups an asset writer contains.
- [`canAdd(_:)`](canadd(__)-8s1oh~ee3732.md) — Determines whether the asset writer supports adding the input group.
