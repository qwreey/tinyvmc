# TinyVMC

> **이 프로그램은 아직 개발중에 있습니다...**

> 배포되지 않은 최신 버전의 개인 라이브러리가 존재합니다, 필요시 최신 버전의 [qwreey-utility-rs](https://github.com/qwreey/qwreey-utility-rs) 를 git 으로 받아 연결하세요.

TinyVMC는 rust 로 작성된 소형 VMC performer 입니다. 이를 통해 live2d 등의 버츄얼 캐릭터의 요소를 제어할 수 있는 고수준 API 를 쉽게 사용할 수 있게됩니다.

TinyVMC에는 몇가지 기능이 내장되어있습니다.

1. Windows, Macos, xorg, xdg-portal (flatpak only) 환경에서 키바인딩을 지원합니다.
2. http 요청을 받아 처리합니다.
3. luau 를 기반으로 프로그래밍이 가능합니다.

## TODO

1. Transition API를 제공합니다
2. Persistent 값의 폴링레이트를 변경할 수 있게 옵션을 추가합니다
3. 로깅 API를 루아 환경에 노출시킵니다
