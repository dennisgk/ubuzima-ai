from pathlib import Path
p=Path('crates/ubuzima-app/src/native.rs');s=p.read_text(encoding='utf-8-sig')
s=s.replace('let im = image::imageops::resize(&im, 224, 224, image::imageops::FilterType::Triangle);','''let native_probabilities=self.metadata["normalization"]=="native_probabilities";
        let im=if native_probabilities{let edge=w.min(h);let cropped=image::imageops::crop_imm(&im,(w-edge)/2,(h-edge)/2,edge,edge).to_image();image::imageops::resize(&cropped,224,224,image::imageops::FilterType::Triangle)}else{image::imageops::resize(&im,224,224,image::imageops::FilterType::Triangle)};
        let mean=if native_probabilities{[0.,0.,0.]}else{[0.485,0.456,0.406]};let std=if native_probabilities{[1.,1.,1.]}else{[0.229,0.224,0.225]};''')
s=s.replace('(p[c] as f32 / 255. - [0.485, 0.456, 0.406][c]) / [0.229, 0.224, 0.225][c]','(p[c] as f32 / 255. - mean[c]) / std[c]')
s=s.replace('let scores = softmax(logits)?;','''let scores=if native_probabilities{if logits.iter().any(|x|!x.is_finite()||*x<0.||*x>1.){return Err("Invalid native probabilities".into())}logits.to_vec()}else{softmax(logits)?};''')
s=s.replace('let checkpoint = match model {','''if model=="MrCzaro/Pressure_sore_classifier_YOLO" {return pressure(path);}
        if model=="Qwen/Qwen2.5-VL-3B-Instruct" {return chat(serde_json::json!({"messages":[{"role":"user","text":"Describe image"}],"image":path,"prompt":"Describe visible features without diagnosing. Return JSON with body_region, image_quality:{usable,issues}, primary_visual_category, visible_findings, uncertainties."}),std::sync::Arc::new(AtomicBool::new(false)));}
        let checkpoint = match model {''')
p.write_text(s,encoding='utf8')
