    if ((*clusterable_object_index_ranges).first_reflection_probe_index_offset
            == (*clusterable_object_index_ranges).first_irradiance_volume_index_offset) {
        radiances.irradiance = vec3(0.0);
        radiances.radiance = vec3(0.0);
        let rnkit_map = light_probes.view_cubemap_index;
        if (rnkit_map < 0) {
            return radiances;
        }
        var rnkit_enable_diffuse = !found_diffuse_indirect;
        @if(LIGHTMAP)
        rnkit_enable_diffuse = rnkit_enable_diffuse &&
            light_probes.view_environment_map_affects_lightmapped_mesh_diffuse != 0u;
        if (rnkit_enable_diffuse) {
            var rnkit_to = quat_rotate(light_probes.view_rotation, N);
            rnkit_to.z = -rnkit_to.z;
            radiances.irradiance = textureSampleLevel(
                bindings::diffuse_environment_maps[rnkit_map],
                bindings::environment_map_sampler,
                rnkit_to,
                0.0).rgb * light_probes.intensity_for_view;
        }
        var rnkit_mirrored = quat_rotate(
            light_probes.view_rotation,
            radiance_sample_direction(N, R, roughness));
        rnkit_mirrored.z = -rnkit_mirrored.z;
        let rnkit_level = perceptual_roughness * f32(textureNumLevels(
            bindings::specular_environment_maps[rnkit_map]) - 1u);
        radiances.radiance = textureSampleLevel(
            bindings::specular_environment_maps[rnkit_map],
            bindings::environment_map_sampler,
            rnkit_mirrored,
            rnkit_level).rgb * light_probes.intensity_for_view;
        return radiances;
    }

    // Find all reflection probes that contain the fragment. We're going to
    // accumulate all the radiance and irradiance from them in a weighted sum.
