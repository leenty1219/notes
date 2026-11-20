//! # c10_const_generics：常量泛型 `const N: usize`
//!
//! 运行：`cargo run -p lab --bin c10_const_generics`
//!
//! 观察：同一个函数 / 结构体可以对不同长度的数组工作，长度是类型的一部分，编译期检查。
//!
//! ## 试着改改
//! 1. 把 `sum_array([1, 2, 3])` 传给一个要求 `[i32; 4]` 的函数：E0308（长度不同 = 类型不同）。
//! 2. 用 `Matrix<2, 3>` 去乘 `Matrix<2, 3>`：E0308，内维不匹配，编译期就拦下形状错误。
//! 3. 把 `const N: usize` 改成 `const N: f64`：报错 `f64 is forbidden as the type of a const generic parameter`（只允许整数、bool、char）。
//! 4. 写 `RingBuffer::<i32, 0>::new()`：E0080 `evaluation panicked: 容量必须大于 0`——运行期 panic 变成了编译期错误。
//!

use std::fmt::Debug;

/// 对任意长度的数组求和：N 由实参推断。
fn sum_array<const N: usize>(arr: [i32; N]) -> i32 {
    arr.iter().sum()
}

/// 返回一个长度为 N 的、每个元素为 T::default() 的数组。
fn zeros<T: Default + Copy, const N: usize>() -> [T; N] {
    [T::default(); N]
}

/// 固定容量的环形缓冲区：容量 N 在类型里，不需要堆分配。
#[derive(Debug)]
struct RingBuffer<T, const N: usize> {
    data: [Option<T>; N],
    head: usize,
    len: usize,
}

impl<T: Copy + Debug, const N: usize> RingBuffer<T, N> {
    // 关联常量里做编译期断言：N == 0 时编译失败（在被实例化时才触发）。
    const CHECK: () = assert!(N > 0, "容量必须大于 0");

    fn new() -> Self {
        let () = Self::CHECK;
        RingBuffer {
            data: [None; N],
            head: 0,
            len: 0,
        }
    }
    fn push(&mut self, v: T) {
        let idx = (self.head + self.len) % N;
        if self.len == N {
            // 满了：覆盖最旧的
            self.data[self.head] = Some(v);
            self.head = (self.head + 1) % N;
        } else {
            self.data[idx] = Some(v);
            self.len += 1;
        }
    }
    fn to_vec(&self) -> Vec<T> {
        (0..self.len)
            .filter_map(|i| self.data[(self.head + i) % N])
            .collect()
    }
    const fn capacity(&self) -> usize {
        N
    }
}

/// R×C 矩阵；乘法要求 左.C == 右.R，由类型系统保证。
#[derive(Debug, Clone, Copy)]
struct Matrix<const R: usize, const C: usize>([[i32; C]; R]);

impl<const R: usize, const C: usize> Matrix<R, C> {
    fn mul<const K: usize>(&self, rhs: &Matrix<C, K>) -> Matrix<R, K> {
        let mut out = [[0; K]; R];
        for (i, row) in out.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate() {
                *cell = (0..C).map(|k| self.0[i][k] * rhs.0[k][j]).sum();
            }
        }
        Matrix(out)
    }
}

fn main() {
    println!("[步骤1] 数组长度是类型的一部分，N 自动推断");
    println!("  sum([1,2,3])     = {}", sum_array([1, 2, 3]));
    println!("  sum([10;5])      = {}", sum_array([10; 5]));

    println!("[步骤2] 显式给出常量实参：用 turbofish");
    let z = zeros::<u8, 4>();
    println!("  zeros::<u8,4>()  = {z:?}");
    let z2: [f32; 2] = zeros(); // 也可以靠类型标注推断 N
    println!("  zeros 推断       = {z2:?}");

    println!("[步骤3] 固定容量环形缓冲区 RingBuffer<T, 3>");
    let mut rb = RingBuffer::<i32, 3>::new();
    for i in 1..=5 {
        rb.push(i);
        println!("  push({i}) -> {:?} (容量 {})", rb.to_vec(), rb.capacity());
    }
    println!(
        "  size_of RingBuffer<u8,3> = {} 字节（无堆分配）",
        size_of::<RingBuffer<u8, 3>>()
    );

    println!("[步骤4] 编译期检查形状的矩阵乘法 (2x3) * (3x2) = (2x2)");
    let a = Matrix([[1, 2, 3], [4, 5, 6]]);
    let b = Matrix([[7, 8], [9, 10], [11, 12]]);
    let c = a.mul(&b);
    println!("  结果 = {:?}", c.0);

    println!(
        "[步骤5] 标准库里的常量泛型：[T; N] 的 Default/Debug/IntoIterator 都是对任意 N 实现的"
    );
    let arr = [1, 2, 3, 4, 5, 6];
    let doubled = arr.map(|x| x * 2); // [T; N]::map 返回 [U; N]
    println!("  map 之后 = {doubled:?}");
    let (head, tail) = arr.split_at(2);
    println!("  split_at = {head:?} | {tail:?}");
    let chunks: Vec<[i32; 3]> = arr.chunks_exact(3).map(|c| c.try_into().unwrap()).collect();
    println!("  切片 -> 数组 (TryFrom) = {chunks:?}");
}
