fn main() {
	let mut list = vec![1, 2, 3];

	println!("Before defining closure: {:?}", list);

											//listをpushの中で可変参照
	let mut borrows_mutably = || list.push(7);

//コンパイルエラーになる
//	println!("listをborrowが借用している途中でlistを使おうとする。list: {:?}", list);

	borrows_mutably();

	println!("After calling closure: {:?}", list);
}