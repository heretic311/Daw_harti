// Пример использования крейта `ringbuf` (иллюстративный фрагмент из переписки).
use ringbuf::{traits::*, HeapRb};

// 1. Выделяем память ОДИН РАЗ при создании плагина (например, на 4096 семплов)
let rb = HeapRb::<f32>::new(4096);
let (mut producer, mut consumer) = rb.split();

// 2. В DSP-потоке (функция process):
// Пытаемся записать семпл. Если буфер полон — просто пропускаем без ожидания!
for sample in samples {
    let _ = producer.try_push(sample);
}

// 3. В UI-потоке (раз в кадр при отрисовке осциллографа):
// Забираем всё, что успел накопить DSP-поток, без единого мьютекса
while let Some(sample) = consumer.try_pop() {
    waveform_history.push(sample);
}
