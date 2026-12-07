---
title: "requestHistoricalLocations(purposeKey:sampleCount:completionHandler:)"
path: /documentation/corelocation/cllocationmanager/requesthistoricallocations(purposekey:samplecount:completionhandler:)
url: https://developer.apple.com/documentation/corelocation/cllocationmanager/requesthistoricallocations(purposekey:samplecount:completionhandler:)
kind: method
module: Core Location
platforms: "watchOS 9.0+"
---

# requestHistoricalLocations(purposeKey:sampleCount:completionHandler:)

*Instance Method*

**Availability:** watchOS 9.0+

```swift
func requestHistoricalLocations(purposeKey: String, sampleCount: Int, completionHandler handler: @escaping @Sendable ([CLLocation], (any Error)?) -> Void)
```
*Platforms: watchOS*

```swift
func historicalLocations(purposeKey: String, sampleCount: Int) async throws -> [CLLocation]
```
*Platforms: watchOS*

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func historicalLocations(purposeKey: String, sampleCount: Int) async throws -> [CLLocation]
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).
