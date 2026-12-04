---
title: "AVSampleBufferRenderSynchronizer"
path: /documentation/avfoundation/avsamplebufferrendersynchronizer
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrendersynchronizer
kind: class
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# AVSampleBufferRenderSynchronizer

*Class*

An object used to synchronize multiple queued sample buffers to a single timeline.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class AVSampleBufferRenderSynchronizer
```

## Mentioned in

- [Implementing flexible enhanced buffering for your content](implementing-flexible-enhanced-buffering-for-your-content.md)
- [Supporting AirPlay in your app](supporting-airplay-in-your-app.md)

## Overview

This class synchronizes multiple objects that conform to [`AVQueuedSampleBufferRendering`](avqueuedsamplebufferrendering.md) to a single timeline.

## Topics

### Managing renderers

- [`renderers`](avsamplebufferrendersynchronizer/renderers.md) — An array of queued sample buffer renderers currently attached to the synchronizer. *(deprecated)*
- [`addRenderer(_:)`](avsamplebufferrendersynchronizer/addrenderer(__)~5787cd.md) — Adds a renderer to the list of renderers under the synchronizer’s control. *(deprecated)*
- [`removeRenderer(_:at:completionHandler:)`](avsamplebufferrendersynchronizer/removerenderer(__at_completionhandler_)~8e4883.md) — Removes a renderer from the synchronizer. *(deprecated)*

### Accessing time information

- [`currentTime()`](avsamplebufferrendersynchronizer/currenttime().md) — Returns the current time of the synchronizer.
- [`timebase`](avsamplebufferrendersynchronizer/timebase.md) — The synchronizer’s rendering timebase which determines how it interprets timestamps.
- [`rate`](avsamplebufferrendersynchronizer/rate.md) — The current playback rate.
- [`setRate(_:time:)`](avsamplebufferrendersynchronizer/setrate(__time_)~f294af.md) — Sets the renderer’s time and rate.
- [`setRate(_:time:atHostTime:)`](avsamplebufferrendersynchronizer/setrate(__time_athosttime_)~012339.md) — Sets the playback rate and the relationship between the current time and host time.
- [`rateDidChangeNotification`](avsamplebufferrendersynchronizer/ratedidchangenotification.md) — The synchronizer’s rendering rate changed.
- [`delaysRateChangeUntilHasSufficientMediaData`](avsamplebufferrendersynchronizer/delaysratechangeuntilhassufficientmediadata.md) — A Boolean value that Indicates whether the playback should start immediately on rate change requests.

### Observing time

- [`addPeriodicTimeObserver(forInterval:queue:using:)`](avsamplebufferrendersynchronizer/addperiodictimeobserver(forinterval_queue_using_)~e3ea40.md) — Requests invocation of a block during rendering at specified time intervals.
- [`addBoundaryTimeObserver(forTimes:queue:using:)`](avsamplebufferrendersynchronizer/addboundarytimeobserver(fortimes_queue_using_)~692c0f.md) — Requests invocation of a block when specified times are traversed during normal rendering.
- [`removeTimeObserver(_:)`](avsamplebufferrendersynchronizer/removetimeobserver(__)~7b03f0.md) — Cancels the specified time observer.

### Configuring audio behavior

- [`intendedSpatialAudioExperience`](avsamplebufferrendersynchronizer/intendedspatialaudioexperience-3z7d3.md) — The synchronizer’s intended Spatial Audio experience.

### Instance Methods

- [`removeReceiver(_:at:)`](avsamplebufferrendersynchronizer/removereceiver(__at_)-3rrnp~e129c0.md) — Removes a receiver and its renderer from the synchronizer.
- [`removeReceiver(_:at:)`](avsamplebufferrendersynchronizer/removereceiver(__at_)-3yxub~874380.md) — Removes a receiver and its renderer from the synchronizer.
- [`sampleBufferReceiver(adding:)`](avsamplebufferrendersynchronizer/samplebufferreceiver(adding_)-5dw84~687655.md) — Adds a renderer to the list of renderers under the synchronizer’s control and returns a sample buffer receiver to enqueue samples.
- [`sampleBufferReceiver(adding:)`](avsamplebufferrendersynchronizer/samplebufferreceiver(adding_)-rxap~74ecca.md) — Adds a renderer to the list of renderers under the synchronizer’s control and returns a sample buffer receiver to enqueue samples.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Presentation

- [`AVQueuedSampleBufferRendering`](avqueuedsamplebufferrendering.md) — Methods you can implement to enqueue sample buffers for presentation. *(deprecated)*
- [`AVSampleBufferDisplayLayer`](avsamplebufferdisplaylayer.md) — An object that displays compressed or uncompressed video frames.
- [`AVSampleBufferVideoRenderer`](avsamplebuffervideorenderer.md) — An object that enqueues video sample buffers for rendering.
- [`AVSampleBufferAudioRenderer`](avsamplebufferaudiorenderer.md) — An object used to decompress audio and play compressed or uncompressed audio.
