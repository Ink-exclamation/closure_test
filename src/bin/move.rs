use std::thread;

fn main(){
	let list = vec![1, 2, 3];

	println!("Before defining closure: {:?}", list);

	//moveをつけると中で使う変数の所有権を奪う
	thread::spawn(move || println!("From thread: {:?}", list))
		.join()
		.unwrap();

	//コンパイルエラー：listはmoveされたからもう使えない
	//println!("{:?}", list);
}