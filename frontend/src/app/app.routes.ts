import { Routes } from '@angular/router';
import { Room } from './pages/room/room';
import { Login } from './pages/login/login';

export const routes: Routes = [
    {
        path: '/',
        component: Room
    },
    {
        path: '/login',
        component: Login
    }
];
