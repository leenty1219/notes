---
title: "addMetadata(_:completion:)"
path: /documentation/healthkit/hkheartbeatseriesbuilder/addmetadata(_:completion:)
url: https://developer.apple.com/documentation/healthkit/hkheartbeatseriesbuilder/addmetadata(_:completion:)
kind: method
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# addMetadata(_:completion:)

*Instance Method*

Adds metadata to the sample.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func addMetadata(_ metadata: [String : Any], completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func addMetadata(_ metadata: [String : Any]) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Parameters

- `metadata`: The metadata dictionary contains extra information describing all the samples created by the builder. The dictionary’s keys are all strings. The values may be strings, numbers, or date objects. For a complete list of predefined metadata keys, see [Metadata Keys](../metadata-keys.md).

  Using predefined keys helps facilitate sharing data between apps; however, you are also encouraged to create your own, custom keys as needed to extend the samples’ capabilities.
- `completion`: The completion handler called by the builder after it attempts to add the metadata to the series. The completion handler takes the following parameters:

  - **`success`**: A Boolean value that indicates whether the builder successfully added the heartbeat.
- **`error`**: If the `success` parameter is [`false`](../../foundation/nsexpression/false.md), this contains an object that describes the error; otherwise, `nil`.

## Discussion

The builder adds the metadata to the resulting series sample. It incorporates new data using [`addEntries(from:)`](../../foundation/nsmutabledictionary/addentries(from_)~9a040f.md).

## See Also

### Adding Data

- [`addHeartbeatWithTimeInterval(sinceSeriesStartDate:precededByGap:completion:)`](addheartbeatwithtimeinterval(sinceseriesstartdate_precededbygap_completion_)~00bb2b.md) — Adds a heartbeat to the series.
