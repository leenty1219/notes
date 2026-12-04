---
title: "handleFailureInMethod:object:file:lineNumber:description:"
path: /documentation/foundation/nsassertionhandler/handlefailureinmethod:object:file:linenumber:description:
url: https://developer.apple.com/documentation/foundation/nsassertionhandler/handlefailureinmethod:object:file:linenumber:description:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# handleFailureInMethod:object:file:lineNumber:description:

*Instance Method*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (void) handleFailureInMethod:(SEL) selector object:(id) object file:(NSString *) fileName lineNumber:(NSInteger) line description:(NSString *) format;
```

## See Also

### Handling Assertion Failures

- [`current`](current.md) — Returns the `NSAssertionHandler` object associated with the current thread.
- [`handleFailureInFunction:file:lineNumber:description:`](handlefailureinfunction_file_linenumber_description_~2a8dde.md)
