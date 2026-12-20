# Input 사용법

`Input`은 `src/core/input.rs`에 정의된 입력 상태 스냅샷입니다. Win32 메시지(`WM_KEYDOWN`, `WM_MOUSEMOVE`, `WM_SIZE` 등)를 게임 로직이 읽기 쉬운 형태로 변환합니다.

## 전체 흐름

```mermaid
sequenceDiagram
    participant App
    participant Window
    participant Proc as window_proc
    participant Input
    App->>Window: pump_events()
    Window->>Input: begin_frame()
    Note over Input: pressed/released/resized 초기화
    Window->>Proc: DispatchMessageW
    Proc->>Input: on_key_down / on_mouse_move / on_resize
    Window-->>App: true
    App->>Window: input()
    Window-->>App: Ref<Input>
    App->>App: update(dt, &input)
```

1. `Window::pump_events()`가 시작될 때 `Input::begin_frame()`이 호출됩니다.
2. 메시지 루프에서 입력 메시지가 들어오면 `Input`의 `on_*` 메서드가 상태를 갱신합니다.
3. `pump_events()`가 끝나면 `App`이 `window.input()`으로 `Ref<Input>`을 얻습니다.
4. `App::update` → `Scene::update` → `Script::update`로 `&Input`이 전달됩니다.
5. 다음 프레임의 `pump_events()`에서 다시 `begin_frame()`이 호출됩니다.

## 필드

| 필드 | 의미 | 수명 |
|---|---|---|
| `keys_down` | 현재 눌려 있는 키 | 프레임을 넘어 유지 |
| `keys_pressed` | 이번 프레임에 새로 눌린 키 | 프레임 시작 시 초기화 |
| `keys_released` | 이번 프레임에 새로 뗀 키 | 프레임 시작 시 초기화 |
| `mouse_x`, `mouse_y` | 마지막 마우스 위치 (클라이언트 좌표) | 유지 |
| `mouse_down` | 현재 눌려 있는 마우스 버튼 | 유지 |
| `mouse_pressed` | 이번 프레임에 새로 눌린 버튼 | 프레임 시작 시 초기화 |
| `mouse_released` | 이번 프레임에 새로 뗀 버튼 | 프레임 시작 시 초기화 |
| `resized` | 이번 프레임에 리사이즈가 있었는지 | 프레임 시작 시 초기화 |
| `client_width`, `client_height` | 마지막 클라이언트 크기 | 유지 |

## 메서드

### 키보드

| 메서드 | 설명 |
|---|---|
| `key_down(vk)` | 지금 눌려 있으면 `true` |
| `key_pressed(vk)` | 이번 프레임에 새로 눌렸으면 `true` |
| `key_released(vk)` | 이번 프레임에 새로 뗐으면 `true` |

### 마우스

| 메서드 | 설명 |
|---|---|
| `mouse_position()` | `(x, y)` |
| `mouse_down(button)` | 지금 눌려 있으면 `true` |
| `mouse_pressed(button)` | 이번 프레임에 새로 눌렸으면 `true` |
| `mouse_released(button)` | 이번 프레임에 새로 뗐으면 `true` |

`MouseButton`은 `Left`, `Right`, `Middle`입니다.

### 창

| 메서드 | 설명 |
|---|---|
| `resized()` | 이번 프레임에 리사이즈가 있었으면 `true` |
| `client_size()` | `(width, height)` |

## down / pressed / released

가장 중요한 구분입니다.

```rust
fn on_key_down(&mut self, vk: u32) {
    if self.keys_down.insert(vk) {
        self.keys_pressed.insert(vk);
    }
}

fn on_key_up(&mut self, vk: u32) {
    if self.keys_down.remove(&vk) {
        self.keys_released.insert(vk);
    }
}
```

- `keys_down.insert(vk)`는 **키가 원래 없었을 때만** `true`를 반환합니다.
- 그래서 키를 누르고 있는 동안 `WM_KEYDOWN`이 반복(auto-repeat)되어도 `keys_pressed`에는 한 번만 들어갑니다.
- `keys_down.remove(&vk)`는 **키가 실제로 눌려 있었을 때만** `true`를 반환합니다.
- 그래서 짝이 맞는 `released`만 기록됩니다.

| 상태 | 의미 | 사용 예 |
|---|---|---|
| `key_down` | 누르고 있는 동안 계속 `true` | 이동, 달리기 |
| `key_pressed` | 누른 **그 프레임만** `true` | 점프, 발사 |
| `key_released` | 뗀 **그 프레임만** `true` | 차지 샷, 키 해제 처리 |

마우스 버튼도 `on_mouse_down`/`on_mouse_up`에서 같은 패턴을 씁니다.

## 사용 예

### 키보드

```rust
use crate::core::window::Input;

const VK_LEFT: u32 = 0x25;
const VK_RIGHT: u32 = 0x27;
const VK_SPACE: u32 = 0x20;

fn update(&mut self, dt: f32, input: &Input) {
    if input.key_down(VK_RIGHT) {
        // 오른쪽으로 이동
    }

    if input.key_pressed(VK_SPACE) {
        // 점프
    }
}
```

### 마우스

```rust
use crate::core::window::{Input, MouseButton};

fn update(&mut self, dt: f32, input: &Input) {
    if input.mouse_pressed(MouseButton::Left) {
        let (x, y) = input.mouse_position();
        // 클릭 처리
    }
}
```

### 리사이즈

```rust
fn update(&mut self, dt: f32, input: &Input) {
    if input.resized() {
        let (w, h) = input.client_size();
        // 리사이즈 처리
    }
}
```

### 스크립트에서 사용

`Script::update`는 매 프레임 `&Input`을 받습니다.

```rust
use crate::core::{
    game_object::GameObject,
    script::Script,
    window::Input,
};

struct PlayerScript;

impl Script for PlayerScript {
    fn start(&mut self, obj: &mut GameObject) {
        // 씬 시작 시 한 번
    }

    fn update(&mut self, obj: &mut GameObject, input: &Input) {
        const VK_LEFT: u32 = 0x25;
        const VK_RIGHT: u32 = 0x27;

        if input.key_down(VK_RIGHT) {
            obj.x_velocity = 100.0;
        } else if input.key_down(VK_LEFT) {
            obj.x_velocity = -100.0;
        } else {
            obj.x_velocity = 0.0;
        }
    }
}
```

`Script::update`에는 `dt`가 전달되지 않습니다. 속도는 초당 단위로 두고, `Scene`의 물리 단계가 `dt`를 곱해 위치를 갱신합니다.

## 가상 키 코드

`Input`은 `u32` 가상 키 코드를 그대로 받습니다. 직접 상수를 정의하거나, `windows-sys`의 `Win32_UI_Input_KeyboardAndMouse` feature를 켜고 `VK_*` 상수를 가져오면 됩니다.

자주 쓰는 값:

| 키 | 값 |
|---|---|
| `VK_LEFT` | `0x25` |
| `VK_UP` | `0x26` |
| `VK_RIGHT` | `0x27` |
| `VK_DOWN` | `0x28` |
| `VK_SPACE` | `0x20` |
| `VK_RETURN` | `0x0D` |
| `VK_ESCAPE` | `0x1B` |
| `VK_A` ~ `VK_Z` | `0x41` ~ `0x5A` |
| `VK_0` ~ `VK_9` | `0x30` ~ `0x39` |

## 주의점

- **`Ref` 수명**: `window.input()`은 `Ref<Input>`을 반환합니다. 이 `Ref`가 살아 있는 동안 `pump_events()`를 다시 호출하면 `borrow_mut()`과 충돌해 panic이 납니다. 현재 `App::run`에서는 `Ref`가 루프 본문 끝에서 드롭되므로 안전합니다.
- **포커스 상실**: `WM_KILLFOCUS`를 처리하지 않아서, 창이 포커스를 잃은 상태에서 키를 떼면 `keys_down`에 키가 남을 수 있습니다. 필요하면 `WM_KILLFOCUS`에서 `keys_down`/`mouse_down`을 clear하는 로직을 추가하는 게 좋습니다.
- **`HashSet` 비용**: 구현이 단순하지만 키마다 해시/할당이 있습니다. 성능이 중요해지면 `[bool; 256]` 비트셋으로 바꿀 수 있습니다.
- **마우스 휠 없음**: 현재 `WM_MOUSEWHEEL`은 처리하지 않습니다.
- **최소화**: `WM_SIZE`에서 `0x0`이 들어올 수 있으므로, `client_size()`를 사용할 때 0을 고려해야 합니다.
- **마우스 위치**: `mouse_position()`은 마지막 이벤트 기준입니다. 프레임 중 마우스가 움직이지 않으면 이전 값이 유지됩니다.

## 관련 파일

| 파일 | 역할 |
|---|---|
| `src/core/input.rs` | `Input`, `MouseButton` |
| `src/core/window.rs` | `Window::pump_events`, `Window::input` |
| `src/core/app.rs` | `App::run`에서 `window.input()`을 읽어 `App::update`로 전달 |
| `src/core/scene.rs` | `Scene::update`에서 `Script::update`로 `&Input` 전달 |
| `src/core/script.rs` | `Script::start`, `Script::update` 정의 |
