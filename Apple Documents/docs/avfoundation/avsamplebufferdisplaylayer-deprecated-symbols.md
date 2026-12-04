---
title: "Deprecated symbols"
path: /documentation/avfoundation/avsamplebufferdisplaylayer-deprecated-symbols
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferdisplaylayer-deprecated-symbols
kind: collectionGroup
module: AVFoundation
---

# Deprecated symbols

*API Collection*

Review unsupported symbols and their replacements.

## Topics

### Initiating media data requests

- [`requestMediaDataWhenReady(on:using:)`](avsamplebufferdisplaylayer/requestmediadatawhenready(on_using_)~1bfb4e.md) — Instructs the target to invoke a client-supplied block repeatedly, at its convenience, in order to gather sample buffers for display. *(deprecated)*
- [`isReadyForMoreMediaData`](avsamplebufferdisplaylayer/isreadyformoremediadata.md) — A Boolean value that indicates the readiness of the layer to accept more sample buffers. *(deprecated)*
- [`requiresFlushToResumeDecoding`](avsamplebufferdisplaylayer/requiresflushtoresumedecoding.md) — A Boolean value that indicates whether the layer needs to flush its state to continue decoding frames. *(deprecated)*
- [`stopRequestingMediaData()`](avsamplebufferdisplaylayer/stoprequestingmediadata().md) — Cancels any current media data request. *(deprecated)*
- [`hasSufficientMediaDataForReliablePlaybackStart`](avsamplebufferdisplaylayer/hassufficientmediadataforreliableplaybackstart.md) — A Boolean value that indicates whether the enqueued media data meets the renderer’s preroll level. *(deprecated)*

### Flushing sample buffers

- [`flush()`](avsamplebufferdisplaylayer/flush().md) — Instructs the layer to discard any enqueued sample buffers that are pending. *(deprecated)*
- [`flushAndRemoveImage()`](avsamplebufferdisplaylayer/flushandremoveimage().md) — Instructs the layer to discard pending enqueued sample buffers and remove any currently displayed image. *(deprecated)*

### Configuring the timebase

- [`timebase`](avsamplebufferdisplaylayer/timebase.md) — The renderer’s timebase, which determines how the layer interprets time stamps. *(deprecated)*

### Enqueuing the sample buffer

- [`enqueue(_:)`](avsamplebufferdisplaylayer/enqueue(__)~79b204.md) — Sends a sample buffer for display. *(deprecated)*

### Getting display layer settings

- [`status`](avsamplebufferdisplaylayer/status.md) — The ability of the display layer to be used for enqueuing sample buffers. *(deprecated)*
- [`AVQueuedSampleBufferRenderingStatus`](avqueuedsamplebufferrenderingstatus.md) — The statuses for sample buffer rendering. *(deprecated)*

### Handling errors

- [`error`](avsamplebufferdisplaylayer/error.md) — The error that caused the failure. *(deprecated)*
