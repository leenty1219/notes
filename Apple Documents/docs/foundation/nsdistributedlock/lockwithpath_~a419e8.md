---
title: "lockWithPath:"
path: /documentation/foundation/nsdistributedlock/lockwithpath:
url: https://developer.apple.com/documentation/foundation/nsdistributedlock/lockwithpath:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# lockWithPath:

*Type Method*

Returns an `NSDistributedLock` object initialized to use as the locking object the file-system entry specified by a given path.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```occ
+ (NSDistributedLock *) lockWithPath:(NSString *) path;
```

## Parameters

- `path`: All of `path` up to the last component itself must exist. You can use [`FileManager`](../filemanager.md) to create (and set permissions) for any nonexistent intermediate directories.

## Return Value

An `NSDistributedLock` object initialized to use as the locking object the file-system entry specified by `path`.

## Discussion

For applications to use the lock, `path` must be accessible to—and writable by—all hosts on which the applications might be running.

## See Also

### Related Documentation

- [Threading Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Multithreading/Introduction/Introduction.html#//apple_ref/doc/uid/10000057i)

### Creating an NSDistributedLock

- [`init(path:)`](init(path_)~ff8356.md) — Initializes an `NSDistributedLock` object to use as the lock the file-system entry specified by a given path.
