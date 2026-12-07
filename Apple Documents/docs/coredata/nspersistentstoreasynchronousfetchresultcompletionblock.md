---
title: "NSPersistentStoreAsynchronousFetchResultCompletionBlock"
path: /documentation/coredata/nspersistentstoreasynchronousfetchresultcompletionblock
url: https://developer.apple.com/documentation/coredata/nspersistentstoreasynchronousfetchresultcompletionblock
kind: typealias
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# NSPersistentStoreAsynchronousFetchResultCompletionBlock

*Type Alias*

A completion block that an asynchronous fetch request calls with a result.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias NSPersistentStoreAsynchronousFetchResultCompletionBlock = (NSAsynchronousFetchResult<any NSFetchRequestResult>) -> Void
```

## Parameters

- `result`: The result of the fetch request.
