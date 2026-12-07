---
title: "AVPlayerItemMetadataCollector"
path: /documentation/avfoundation/avplayeritemmetadatacollector
url: https://developer.apple.com/documentation/avfoundation/avplayeritemmetadatacollector
kind: class
module: AVFoundation
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.11.3+, tvOS 9.2+, visionOS 1.0+, watchOS 2.3+"
---

# AVPlayerItemMetadataCollector

*Class*

An object used to capture the date range metadata defined for an HTTP Live Streaming asset.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.11.3+, tvOS 9.2+, visionOS 1.0+, watchOS 2.3+

```swift
class AVPlayerItemMetadataCollector
```

## Overview

You can use the HLS `#EXT-X-DATERANGE` tag to define date range metadata in a media playlist. This tag is useful for defining timed metadata for interstitial regions such as advertisements, but can be used to define any timed metadata needed by your stream. To access this metadata when the stream is played using an [`AVPlayer`](avplayer.md), you create an instance of `AVPlayerItemMetadataCollector`, configure its delegate object (see [`AVPlayerItemMetadataCollectorPushDelegate`](avplayeritemmetadatacollectorpushdelegate.md)), and add it as a media data collector to the [`AVPlayerItem`](avplayeritem.md) (see example).

**Swift**

```swift
class PlaybackController: NSObject, AVPlayerItemMetadataCollectorPushDelegate {
    
    let player = AVPlayer()
    var playerItem: AVPlayerItem!
    var metadataCollector: AVPlayerItemMetadataCollector!
    
    func prepareToPlay(url: URL) {
        metadataCollector = AVPlayerItemMetadataCollector()
        metadataCollector.setDelegate(self, queue: DispatchQueue.main)
        
        playerItem = AVPlayerItem(url: url)
        playerItem.add(metadataCollector)
        
        player.replaceCurrentItem(with: playerItem)
    }
    
    func metadataCollector(_ metadataCollector: AVPlayerItemMetadataCollector,
                           didCollect metadataGroups: [AVDateRangeMetadataGroup],
                           indexesOfNewGroups: IndexSet,
                           indexesOfModifiedGroups: IndexSet) {
        // Process metadata
    }
}
```

**Objective-C**

```objc
// Adopts AVPlayerItemMetadataCollectorPushDelegate
@implementation PlaybackController
 
- (void)prepareToPlay:(NSURL *)url {
    self.metadataCollector = [[AVPlayerItemMetadataCollector alloc] init];
    [self.metadataCollector setDelegate:self queue:dispatch_get_main_queue()];
 
    self.playerItem = [AVPlayerItem playerItemWithURL:url];
    [self.playerItem addMediaDataCollector:self.metadataCollector];
 
    self.player = [AVPlayer playerWithPlayerItem:self.playerItem];
}
 
- (void)metadataCollector:(AVPlayerItemMetadataCollector *)metadataCollector
didCollectDateRangeMetadataGroups:(NSArray<AVDateRangeMetadataGroup *> *)metadataGroups
       indexesOfNewGroups:(NSIndexSet *)indexesOfNewGroups
  indexesOfModifiedGroups:(NSIndexSet *)indexesOfModifiedGroups {
    // Process metadata
}
 
@end
```

Creating an `AVPlayerItemMetadataCollector` as shown in the example, will capture all `#EXT-X-DATERANGE` metadata defined in your stream. If you would like to filter the output to only the metadata of interest, you can create an instance to filter by identifier and/or classifying labels using the [`init(identifiers:classifyingLabels:)`](avplayeritemmetadatacollector/init(identifiers_classifyinglabels_)~b1c0c1.md) initializer.

## Topics

### Creating a metadata collector

- [`init(identifiers:classifyingLabels:)`](avplayeritemmetadatacollector/init(identifiers_classifyinglabels_)~b1c0c1.md) — Creates a metadata collector to access a stream’s metadata groups matching the specified array of identifiers and classifying labels.

### Accessing the delegate and callback queue

- [`setDelegate(_:queue:)`](avplayeritemmetadatacollector/setdelegate(__queue_)~ff6015.md) — Sets the delegate and a dispatch queue on which the delegate will be called.
- [`delegate`](avplayeritemmetadatacollector/delegate.md) — Accesses the metadata collector’s delegate object.
- [`AVPlayerItemMetadataCollectorPushDelegate`](avplayeritemmetadatacollectorpushdelegate.md) — A protocol you implement to receive metadata callbacks from a player item metadata collector.
- [`delegateQueue`](avplayeritemmetadatacollector/delegatequeue.md) — The dispatch queue on which the delegate’s methods are called.

## Relationships

### Inherits From

- [`AVPlayerItemMediaDataCollector`](avplayeritemmediadatacollector.md) — The abstract base for media data collectors.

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

### Timed metadata

- [Presenting chapter markers](presenting-chapter-markers.md) — Add chapter markers to enable users to quickly navigate your content.
- [`AVMetadataGroup`](avmetadatagroup.md) — A collection of metadata items associated with a timeline segment.
- [`AVTimedMetadataGroup`](avtimedmetadatagroup.md) — A collection of metadata items that are valid for use during a specific time range.
- [`AVMutableTimedMetadataGroup`](avmutabletimedmetadatagroup.md) — A mutable collection of metadata items that are valid for use during a specific time range.
- [`AVDateRangeMetadataGroup`](avdaterangemetadatagroup.md) — A collection of metadata items that are valid for use within a specific date range.
- [`AVMutableDateRangeMetadataGroup`](avmutabledaterangemetadatagroup.md) — A mutable collection of metadata items that are valid for use within a specific range of dates.
- [`AVPlayerItemMediaDataCollector`](avplayeritemmediadatacollector.md) — The abstract base for media data collectors.
