use std::env;
use std::process;

// Rustで実行されると、まずこの関数が呼ばれます。
fn main() {
    // env::args() はコマンドライン引数を1つずつ取り出す仕組みです。
    // skip(1) は先頭の「実行ファイル名」を除外し、オプションだけをrun()へ渡します。
    // run()がエラーを返した場合だけ、if letの中の処理が実行されます。
    if let Err(message) = run(env::args().skip(1)) {
        // eprintln! は標準エラー出力へ文字を表示します。
        eprintln!("Error: {message}");
        // 終了コード1は「処理が失敗したこと」を呼び出し元へ伝えます。
        process::exit(1);
    }
}

// コマンドライン引数を解析し、挨拶を表示する処理です。
// 戻り値の Result<(), String> は「成功なら()、失敗ならStringで理由を返す」を表します。
fn run(args: impl IntoIterator<Item = String>) -> Result<(), String> {
    // 引数を順番に取り出せるイテレータへ変換します。
    let mut args = args.into_iter();
    // 名前が指定されなかった場合に使う、既定値です。
    let mut name = String::from("World");

    // 引数がある間は、次の引数を1つずつ取り出して処理します。
    while let Some(arg) = args.next() {
        // 受け取った文字列がどのオプションか判定します。
        match arg.as_str() {
            // 名前を指定する --name と短縮形 -n の両方を同じ処理にします。
            "--name" | "-n" => {
                // 次の引数を名前として取得します。
                // ない場合は ok_or_else() がエラー文字列を作って処理を終了します。
                name = args
                    .next()
                    .ok_or_else(|| String::from("--name needs a value. Example: --name Taro"))?;
            }
            // ヘルプを表示する --help と短縮形 -h の両方です。
            "--help" | "-h" => {
                print_help();
                // Ok(()) は「正常に処理が完了したこと」を表します。
                return Ok(());
            }
            // 上のどのオプションにも一致しない場合は、未知の引数としてエラーにします。
            other => {
                return Err(format!(
                    "Unknown argument: {other}. Run with --help for usage."
                ));
            }
        }
    }

    // greeting()で挨拶文を作り、println!で画面へ表示します。
    println!("{}", greeting(&name));
    // 引数解析と挨拶表示が完了したことを呼び出し元へ伝えます。
    Ok(())
}

// &strは文字列の参照、Stringは所有する文字列型です。
// ここでは実際の文字列をコピーせず参照だけを受け取って、挨拶文を作ります。
fn greeting(name: &str) -> String {
    // format!は文字列を組み立てます。{name}が引数の内容に置き換わります。
    format!("Hello, {name}!")
}

// コマンドの使い方を表示する関数です。
fn print_help() {
    println!("gh-hello - a tiny Rust GitHub CLI extension\n");
    println!("USAGE:");
    println!("  gh hello [--name NAME]");
    println!("\nOPTIONS:");
    println!("  -n, --name NAME  The name to greet (default: World)");
    println!("  -h, --help       Print this help message");
}

// cfg(test)は「テスト実行時だけ、このモジュールをコンパイルする」という指定です。
#[cfg(test)]
mod tests {
    // 上の関数や型をテストモジュール内でも使えるように取り込みます。
    use super::greeting;

    // #[test]で、この関数がテストであることを示します。
    #[test]
    fn greets_the_given_name() {
        // greeting()の結果が「Hello, Taro!」と完全に一致するか確認します。
        assert_eq!(greeting("Taro"), "Hello, Taro!");
    }

    #[test]
    fn greets_world() {
        assert_eq!(greeting("World"), "Hello, World!");
    }
}
