---
title: "urlSession(_:assetDownloadTask:didLoad:totalTimeRangesLoaded:timeRangeExpectedToLoad:)"
path: /documentation/avfoundation/avassetdownloaddelegate/urlsession(_:assetdownloadtask:didload:totaltimerangesloaded:timerangeexpectedtoload:)
url: https://developer.apple.com/documentation/avfoundation/avassetdownloaddelegate/urlsession(_:assetdownloadtask:didload:totaltimerangesloaded:timerangeexpectedtoload:)
kind: method
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# urlSession(_:assetDownloadTask:didLoad:totalTimeRangesLoaded:timeRangeExpectedToLoad:)

*Instance Method*

Tells the delegate that a download task loaded a new time range.

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
optional func urlSession(_ session: URLSession, assetDownloadTask: AVAssetDownloadTask, didLoad timeRange: CMTimeRange, totalTimeRangesLoaded loadedTimeRanges: [NSValue], timeRangeExpectedToLoad: CMTimeRange)
```

## Parameters

- `session`: The session the asset download task is on.
- `assetDownloadTask`: The download task that loaded a new time range.
- `timeRange`: A [`CMTimeRange`](../../coremedia/cmtimerange.md) value that indicates the time range the task loaded since the last call to this method.
- `loadedTimeRanges`: An array of [`CMTimeRange`](../../coremedia/cmtimerange.md) values that indicate the time ranges the task has downloaded so far.
- `timeRangeExpectedToLoad`: A [`CMTimeRange`](../../coremedia/cmtimerange.md) value that indicates the expected duration of the downloaded asset.

## Discussion

Implement this method to track the download status of an asset. The following example shows how to calculate the percentage complete for the current download.

**Swift**

```swift
func urlSession(_ session: URLSession, assetDownloadTask: AVAssetDownloadTask, didLoad timeRange: CMTimeRange, totalTimeRangesLoaded loadedTimeRanges: [NSValue], timeRangeExpectedToLoad: CMTimeRange) {
    var percentageComplete = 0.0
    // Iterate over loaded time ranges
    for value in loadedTimeRanges {
        // Unpack CMTimeRange value
        let loadedTimeRange = value.timeRangeValue
        percentageComplete += loadedTimeRange.duration.seconds / timeRangeExpectedToLoad.duration.seconds
    }
    percentageComplete *= 100
    // Updated interested observers of percentage change
}
```

**Objective-C**

```objc
- (void)URLSession:(NSURLSession *)session assetDownloadTask:(AVAssetDownloadTask *)assetDownloadTask
                                            didLoadTimeRange:(CMTimeRange)timeRange
                                       totalTimeRangesLoaded:(NSArray<NSValue *> *)loadedTimeRanges
                                     timeRangeExpectedToLoad:(CMTimeRange)timeRangeExpectedToLoad {
    double percentageComplete = 0.0f;
    // Iterate over loaded time ranges
    for (NSValue *value in loadedTimeRanges) {
        // Unpack CMTimeRange value
        CMTimeRange loadedTimeRange = value.CMTimeRangeValue;
        percentageComplete +=
            CMTimeGetSeconds(loadedTimeRange.duration) / CMTimeGetSeconds(timeRangeExpectedToLoad.duration);
    }
    percentageComplete *= 100;
    // Updated interested observers of percentage change
}
```

## See Also

### Responding to download events

- [`urlSession(_:assetDownloadTask:didResolve:)`](urlsession(__assetdownloadtask_didresolve_)~6ed135.md) — Tells the delegate that a download task resolved the media selection to download, including any automatic selections.
- [`urlSession(_:assetDownloadTask:didFinishDownloadingTo:)`](urlsession(__assetdownloadtask_didfinishdownloadingto_)~756f10.md) — Tells the delegate that a download task finished downloading the requested asset. *(deprecated)*
- [`urlSession(_:assetDownloadTask:willDownloadVariants:)`](urlsession(__assetdownloadtask_willdownloadvariants_)~4158f2.md) — Tells the delegate that a download task completed variant selection.
- [`urlSession(_:assetDownloadTask:willDownloadTo:)`](urlsession(__assetdownloadtask_willdownloadto_)~4e6829.md) — Tells the delegate when a download task determines its download location.
- [`urlSession(_:assetDownloadTask:didReceive:)`](urlsession(__assetdownloadtask_didreceive_)~6955c1.md) — Sent when a download task receives an AVMetricEvent.
