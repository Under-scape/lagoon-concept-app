import { inject } from '@angular/core';
import { CanActivateFn, Router } from '@angular/router';
import { Api } from '../services/api';
import { CookieService } from 'ngx-cookie-service';

export const AuthGuard: CanActivateFn = async (route, state) => {
    const api = inject(Api);
    const cookies = inject(CookieService);
    const router = inject(Router);

    const jwt = cookies.get('jwt');

    if (jwt == '') {
        window.location.href = '/login';
        return false;
    }

    try {
        api.jwt = jwt;
        const r = await api.get_me();
        const room = await api.get_room();
        api.user.set(r.data);
        api.room.set(room.data);
        return true;
    } catch (error) {
        window.location.href = '/login';
        return false;
    }
};
