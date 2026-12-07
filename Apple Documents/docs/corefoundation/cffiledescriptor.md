---
title: "CFFileDescriptor"
path: /documentation/corefoundation/cffiledescriptor
url: https://developer.apple.com/documentation/corefoundation/cffiledescriptor
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFFileDescriptor

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFFileDescriptor
```

## Overview

The CFFileDescriptor provides an opaque type to monitor file descriptors for read and write activity via CFRunLoop.

You use CFFileDescriptor to monitor file descriptors for read and write activity via CFRunLoop using callbacks. Each call back is one-shot, and must be re-enabled if you want to get another one.

You can re-enable the callback in the callback function itself, but you must completely service the file descriptor before doing so. For example, if you create a CFFileDescriptor for a pipe and get a callback because there are bytes to be read, then if you don’t read all of the bytes but nevertheless re-enable the CFFileDescriptor for read activity, you’ll get called back again immediately.

You can monitor kqueue file descriptors for read activity to find out when an event the kqueue is filtering for has occurred. You are responsible for understanding the use of the kevent() API and inserting and removing filters from the kqueue file descriptor yourself.

The following example takes a UNIX process ID as argument, and watches up to 20 seconds, and reports if the process terminates in that time:

```objc
// cc test.c -framework CoreFoundation -O
#include <CoreFoundation/CoreFoundation.h>
#include <unistd.h>
#include <sys/event.h>
static void noteProcDeath(CFFileDescriptorRef fdref, CFOptionFlags callBackTypes, void *info) {
    struct kevent kev;
    int fd = CFFileDescriptorGetNativeDescriptor(fdref);
    kevent(fd, NULL, 0, &kev, 1, NULL);
    // take action on death of process here
    printf("process with pid '%u' died\n", (unsigned int)kev.ident);
    CFFileDescriptorInvalidate(fdref);
    CFRelease(fdref); // the CFFileDescriptorRef is no longer of any use in this example
}
// one argument, an integer pid to watch, required
int main(int argc, char *argv[]) {
    if (argc < 2) exit(1);
    int fd = kqueue();
    struct kevent kev;
    EV_SET(&kev, atoi(argv[1]), EVFILT_PROC, EV_ADD|EV_ENABLE, NOTE_EXIT, 0, NULL);
    kevent(fd, &kev, 1, NULL, 0, NULL);
    CFFileDescriptorRef fdref = CFFileDescriptorCreate(kCFAllocatorDefault, fd, true, noteProcDeath, NULL);
    CFFileDescriptorEnableCallBacks(fdref, kCFFileDescriptorReadCallBack);
    CFRunLoopSourceRef source = CFFileDescriptorCreateRunLoopSource(kCFAllocatorDefault, fdref, 0);
    CFRunLoopAddSource(CFRunLoopGetMain(), source, kCFRunLoopDefaultMode);
    CFRelease(source);
    // run the run loop for 20 seconds
    CFRunLoopRunInMode(kCFRunLoopDefaultMode, 20.0, false);
    return 0;
}
```

## Topics

### Creating a CFFileDescriptor

- [`CFFileDescriptorCreate(_:_:_:_:_:)`](cffiledescriptorcreate(__________)~6a8766.md) — Creates a new CFFileDescriptor.

### Getting Information About a File Descriptor

- [`CFFileDescriptorGetNativeDescriptor(_:)`](cffiledescriptorgetnativedescriptor(__)~88a6cd.md) — Returns the native file descriptor for a given CFFileDescriptor.
- [`CFFileDescriptorIsValid(_:)`](cffiledescriptorisvalid(__)~b67e00.md) — Returns a Boolean value that indicates whether the native file descriptor for a given CFFileDescriptor is valid.
- [`CFFileDescriptorGetContext(_:_:)`](cffiledescriptorgetcontext(____)~a69e34.md) — Gets the context for a given CFFileDescriptor.

### Invalidating a File Descriptor

- [`CFFileDescriptorInvalidate(_:)`](cffiledescriptorinvalidate(__)~210b39.md) — Invalidates a CFFileDescriptor object.

### Managing Callbacks

- [`CFFileDescriptorEnableCallBacks(_:_:)`](cffiledescriptorenablecallbacks(____)~295bd9.md) — Enables callbacks for a given CFFileDescriptor.
- [`CFFileDescriptorDisableCallBacks(_:_:)`](cffiledescriptordisablecallbacks(____)~e31195.md) — Disables callbacks for a given CFFileDescriptor.

### Creating a Run Loop Source

- [`CFFileDescriptorCreateRunLoopSource(_:_:_:)`](cffiledescriptorcreaterunloopsource(______)~d216db.md) — Creates a new runloop source for a given CFFileDescriptor.

### Getting the CFFileDescriptor Type ID

- [`CFFileDescriptorGetTypeID()`](cffiledescriptorgettypeid().md) — Returns the type identifier for the CFFileDescriptor opaque type.

### Data Types

- [`CFFileDescriptorNativeDescriptor`](cffiledescriptornativedescriptor.md) — Defines a type for the native file descriptor.
- [`CFFileDescriptorCallBack`](cffiledescriptorcallback.md) — Defines a structure for a callback for a CFFileDescriptor.
- [`CFFileDescriptorContext`](cffiledescriptorcontext.md) — Defines a structure for the context of a CFFileDescriptor.

### Constants

- [Callback Identifiers](1477595-callback-identifiers.md) — Constants that identify the read and write callbacks.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Opaque Types

- [`CFAllocator`](cfallocator.md)
- [`CFArray`](cfarray.md)
- [`CFAttributedString`](cfattributedstring.md)
- [`CFBag`](cfbag.md)
- [`CFBinaryHeap`](cfbinaryheap.md)
- [`CFBitVector`](cfbitvector.md)
- [`CFBoolean`](cfboolean.md)
- [`CFBundle`](cfbundle.md)
- [`CFCalendar`](cfcalendar.md)
- [`CFCharacterSet`](cfcharacterset.md)
- [`CFData`](cfdata.md)
- [`CFDate`](cfdate.md)
- [`CFDateFormatter`](cfdateformatter.md)
- [`CFDictionary`](cfdictionary.md)
- [`CFError`](cferror.md)
