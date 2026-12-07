---
title: "finishSeries(metadata:endDate:completion:)"
path: /documentation/healthkit/hkquantityseriessamplebuilder/finishseries(metadata:enddate:completion:)
url: https://developer.apple.com/documentation/healthkit/hkquantityseriessamplebuilder/finishseries(metadata:enddate:completion:)
kind: method
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+"
---

# finishSeries(metadata:endDate:completion:)

*Instance Method*

Finalizes the series with the provided end date, and returns the resulting quantity samples.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+

```swift
func finishSeries(metadata: [String : Any]?, endDate: Date?, completion: @escaping @Sendable ([HKQuantitySample]?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func finishSeries(metadata: [String : Any]?, endDate: Date?) async throws -> [HKQuantitySample]
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Parameters

- `metadata`: The metadata dictionary contains extra information describing all the samples created by the builder. The dictionary’s keys are all strings. The values may be strings, numbers, or date objects. For a complete list of predefined metadata keys, see [Metadata Keys](../metadata-keys.md).

  Using predefined keys helps facilitate sharing data between apps; however, you are also encouraged to create your own, custom keys as needed to extend the samples’ capabilities.
- `endDate`: The date when the sample ends. If `nil`, the builder uses the latest end date from the contained quantities.

  The sample builder returns an [`HKError.Code.errorInvalidArgument`](../hkerror/code/errorinvalidargument.md) error if the `endDate` is earlier than the builder’s [`startDate`](startdate.md) parameter, or is earlier than the end date of any of the quantities inserted into the builder.
- `completion`: A completion handler, called by the builder after it creates the samples.

  The handler takes the following parameters:

  - ****samples****: The samples returned by the builder, or `nil` if an error occurs.
- ****error****: If an error occurs, this contains an object that describes the error. Otherwise, it is `nil`.

## Discussion

Call [`finishSeries(metadata:endDate:completion:)`](finishseries(metadata_enddate_completion_)~818a27.md) after inserting all the quantities for the series. The series builder then creates one or more samples to represent the series, saves the samples to the HealthKit store, and then passes them to the completion handler.

> **Note**
>
>  The series builder typically creates a single sample that contains all the inserted quantities; however, it may split the quantities up into multiple sample objects.

Calling this method before inserting any samples results in an error. Also, calling this method invalidates the series builder; you cannot call any other series builder methods after calling this method.

## See Also

### Ending the Collection

- [`discard()`](discard().md) — Discards all previously collected data and invalidates the builder.
- [`finishSeries(metadata:completion:)`](finishseries(metadata_completion_)~809e6c.md) — Finalizes the series and returns the resulting quantity samples.
