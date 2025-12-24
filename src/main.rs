struct SegmentTree {
    n: usize,
    tree: Vec<i64>, // Stores the aggregate values (e.g., sum)
    lazy: Vec<i64>, // Stores the pending updates
}

impl SegmentTree {
    /// Creates a new Segment Tree from a slice of data.
    pub fn new(data: &[i64]) -> Self {
        let n = data.len();
        // 4 * n is a safe upper bound for the tree size
        let mut st = SegmentTree {
            n,
            tree: vec![0; 4 * n],
            lazy: vec![0; 4 * n],
        };
        st.build(data, 1, 0, n - 1);
        st
    }

    /// Recursively builds the tree.
    fn build(&mut self, data: &[i64], node: usize, start: usize, end: usize) {
        if start == end {
            self.tree[node] = data[start];
        } else {
            let mid = (start + end) / 2;
            self.build(data, 2 * node, start, mid);
            self.build(data, 2 * node + 1, mid + 1, end);
            // Pull up: current node is sum of children
            self.tree[node] = self.tree[2 * node] + self.tree[2 * node + 1];
        }
    }

    /// Pushes lazy updates down to children.
    /// This is the core logic of "Lazy Propagation".
    fn push(&mut self, node: usize, start: usize, end: usize) {
        if self.lazy[node] != 0 {
            let mid = (start + end) / 2;
            let left_child = 2 * node;
            let right_child = 2 * node + 1;

            // Apply pending update to children's immediate values
            // Value = old_value + (add_amount * range_length)
            self.tree[left_child] += self.lazy[node] * (mid - start + 1) as i64;
            self.tree[right_child] += self.lazy[node] * (end - mid) as i64;

            // Mark children as lazy (aggregate the add_amount)
            self.lazy[left_child] += self.lazy[node];
            self.lazy[right_child] += self.lazy[node];

            // Reset current node's lazy status
            self.lazy[node] = 0;
        }
    }

    /// Public API for range update: Add `val` to all elements in [l, r].
    pub fn update(&mut self, l: usize, r: usize, val: i64) {
        self.update_recursive(1, 0, self.n - 1, l, r, val);
    }

    fn update_recursive(
        &mut self,
        node: usize,
        start: usize,
        end: usize,
        l: usize,
        r: usize,
        val: i64,
    ) {
        if l > end || r < start {
            return; // Out of range
        }

        if l <= start && end <= r {
            // Segment is fully within the update range.
            // Update this node immediately and mark it as lazy.
            self.tree[node] += val * (end - start + 1) as i64;
            self.lazy[node] += val;
        } else {
            // Partial overlap: Push existing lazy down, then recurse.
            self.push(node, start, end);
            let mid = (start + end) / 2;
            self.update_recursive(2 * node, start, mid, l, r, val);
            self.update_recursive(2 * node + 1, mid + 1, end, l, r, val);
            // Pull up: recalculate current node
            self.tree[node] = self.tree[2 * node] + self.tree[2 * node + 1];
        }
    }

    /// Public API for range query: Get sum of [l, r].
    pub fn query(&mut self, l: usize, r: usize) -> i64 {
        self.query_recursive(1, 0, self.n - 1, l, r)
    }

    fn query_recursive(&mut self, node: usize, start: usize, end: usize, l: usize, r: usize) -> i64 {
        if l > end || r < start {
            return 0; // Identity for Sum
        }

        if l <= start && end <= r {
            return self.tree[node];
        }

        // Before going down, we must resolve pending lazy updates
        self.push(node, start, end);

        let mid = (start + end) / 2;
        let left_sum = self.query_recursive(2 * node, start, mid, l, r);
        let right_sum = self.query_recursive(2 * node + 1, mid + 1, end, l, r);

        left_sum + right_sum
    }
}

// Example Usage
fn main() {
    let data = vec![1, 2, 3, 4, 5];
    let mut st = SegmentTree::new(&data);

    // Initial State: [1, 2, 3, 4, 5]
    // Sum of index 0..=4 is 15
    println!("Initial Sum (0-4): {}", st.query(0, 4)); 

    // Add 10 to range [0, 2] -> New state effectively: [11, 12, 13, 4, 5]
    st.update(0, 2, 10);
    
    // Query range [0, 2] -> 11 + 12 + 13 = 36
    println!("Sum (0-2) after update: {}", st.query(0, 2));

    // Query specific index [1, 1] -> 12
    println!("Element at index 1: {}", st.query(1, 1));
}