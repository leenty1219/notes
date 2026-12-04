---
title: "outputMediaDataAvailable:"
path: /documentation/avfoundation/avplayeritemsamplebufferoutputdelegate/outputmediadataavailable:
url: https://developer.apple.com/documentation/avfoundation/avplayeritemsamplebufferoutputdelegate/outputmediadataavailable:
kind: method
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# outputMediaDataAvailable:

*Instance Method*

Invoked when the output becomes ready to deliver a sample buffer.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```occ
- (void) outputMediaDataAvailable:(AVPlayerItemSampleBufferOutput *) output;
```

## See Also

### Responding to output events

- [`outputSequenceWasRestarted:`](outputsequencewasrestarted_~bbd783.md) — Invoked when the output is commencing a new sequence.
