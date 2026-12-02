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
        return router.navigateByUrl('/login');
    }

    try {
        const r = await api.me(jwt);
        api.user.set(r.data);
        return true;
    } catch (error) {
        return router.navigateByUrl('/login');
    }
};
