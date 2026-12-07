---
title: "loadMetadata()"
path: /documentation/coredata/nsincrementalstore/loadmetadata()
url: https://developer.apple.com/documentation/coredata/nsincrementalstore/loadmetadata()
kind: method
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# loadMetadata()

*Instance Method*

Loads the metadata for the store.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func loadMetadata() throws
```

## Discussion

In your implementation of this method, you must validate that the URL used to create the store is usable (the location exists and if necessary is writable, the schema is compatible, and so on) and return an error if there is an issue.

Any subclass of `NSIncrementalStore` which is file-based must be able to handle being initialized with a URL pointing to a zero-length file. This serves as an indicator that a new store is to be constructed at the specified location and allows applications using the store to securely create reservation files in known locations.

## See Also

### Related Documentation

- [Incremental Store Programming Guide](https://developer.apple.com/library/archive/documentation/DataManagement/Conceptual/IncrementalStorePG/Introduction/Introduction.html#//apple_ref/doc/uid/TP40010706)

### Accessing Metadata

- [`identifierForNewStore(at:)`](identifierfornewstore(at_)~cf3360.md) — Returns the identifier for the store at a given URL.
