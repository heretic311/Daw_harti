// Упрощённая схема регистрации callback в daw-engine через cpal (фрагмент из переписки).
let callback = move |output: &mut [f32], _info: &cpal::OutputCallbackInfo| {
    // 1. Забираем новые команды из UI / MIDI (через lock-free rtrb)
    engine.apply_pending_commands();

    // 2. Прогоняем граф дорожек, плагинов, шин и микшера,
    //    заполняя массив output значениями от -1.0 до 1.0
    engine.render_block(output);

    // 3. Отправляем пики / семплы для индикаторов в UI (атомики / rtrb)
    engine.publish_meters();
};
