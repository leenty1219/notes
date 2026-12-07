---
title: "assetWriterInputGroupWithInputs:defaultInput:"
path: /documentation/avfoundation/avassetwriterinputgroup/assetwriterinputgroupwithinputs:defaultinput:
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinputgroup/assetwriterinputgroupwithinputs:defaultinput:
kind: method
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# assetWriterInputGroupWithInputs:defaultInput:

*Type Method*

Returns a new group for the asset writer inputs.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```occ
+ (instancetype) assetWriterInputGroupWithInputs:(NSArray<AVAssetWriterInput *> *) inputs defaultInput:(AVAssetWriterInput *) defaultInput;
```

## Parameters

- `inputs`: The inputs with tracks to arrange into a mutually exclusive group.
- `defaultInput`: The group’s default input.

## Return Value

An asset writer input group.

## Discussion

When you add an input group to an asset writer, the system sets the default input’s [`marksOutputTrackAsEnabled`](../avassetwriterinput/marksoutputtrackasenabled.md) property value to [`true`](../../swift/true.md), and the value of the other inputs in the group to [`false`](../../swift/false.md).

## See Also

### Creating an input group

- [`init(inputs:defaultInput:)`](init(inputs_defaultinput_)~79c4cb.md) — Creates a group for the asset writer inputs.
