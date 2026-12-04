---
title: "Dispatch Semaphore"
path: /documentation/dispatch/dispatch-semaphore
url: https://developer.apple.com/documentation/dispatch/dispatch-semaphore
kind: collectionGroup
module: Dispatch
---

# Dispatch Semaphore

*API Collection*

An object that controls access to a resource across multiple execution contexts through use of a traditional counting semaphore.

## Overview

A dispatch semaphore is an efficient implementation of a traditional counting semaphore. Dispatch semaphores call down to the kernel only when the calling thread needs to be blocked. If the calling semaphore does not need to block, no kernel call is made.

You increment a semaphore count by calling the [`signal()`](dispatchsemaphore/signal().md) method, and decrement a semaphore count by calling [`dispatch_semaphore_wait`](dispatch_semaphore_wait.md) or one of its variants that specifies a timeout.

## Topics

### Creating a Semaphore

- [`init(value:)`](dispatchsemaphore/init(value_)~b6ddcf.md) — Creates new counting semaphore with an initial value.
- [`dispatch_semaphore_t`](dispatch_semaphore_t.md) — A dispatch semaphore object.

## See Also

### Task Synchronization

- [`DispatchSemaphore`](dispatchsemaphore.md) — An object that controls access to a resource across multiple execution contexts through use of a traditional counting semaphore.
- [Dispatch Barrier](dispatch-barrier.md) — A synchronization point for tasks executing in a concurrent dispatch queue.
