---
title: "query"
path: /documentation/cloudkit/ckqueryoperation/query
url: https://developer.apple.com/documentation/cloudkit/ckqueryoperation/query
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# query

*Instance Property*

The query for the search.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
@NSCopying var query: CKQuery? { get set }
```

## Discussion

The initial value of this property is the query that you provide to the [`init(query:)`](init(query_)~725a7d.md) method. When the value in the [`cursor`](cursor-swift.property.md) property is `nil`, the operation uses this property’s value to execute a new search and return its results to your completion handler. If [`cursor`](cursor-swift.property.md) isn’t `nil`, the operation uses the cursor instead.

If you intend to specify or change the value of this property, do so before you execute the operation or submit it to a queue.

## See Also

### Configuring the Query Operation

- [`cursor`](cursor-swift.property.md) — The cursor for continuing the search.
- [`CKQueryOperation.Cursor`](cursor-swift.class.md) — An object that marks the stopping point for a query and the starting point for retrieving the remaining results.
- [`zoneID`](zoneid.md) — The ID of the record zone that contains the records to search.
- [`resultsLimit`](resultslimit.md) — The maximum number of records to return at one time.
- [`maximumResults`](maximumresults.md) — A constant value that represents the maximum number of results CloudKit retrieves.
- [`desiredKeys`](desiredkeys-7qrse.md) — The fields of the records to fetch.
