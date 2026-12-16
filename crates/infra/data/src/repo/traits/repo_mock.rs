/*
 * Copyright (C) 2026 - Universidad Politécnica de Madrid - UPM
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

/// mockall double of a repository trait: the CRUD, the paged listing if the table has one, and
/// the trait's own methods. Each `&self` is written again here: with `async_trait`, a receiver
/// from the caller would not see the `self` of the bodies mockall writes.
macro_rules! repo_mock {
    ($name:ident<$model:ident, $plan:ident> $(paged by $filter:ident;)? { $($methods:tt)* }) => {
        repo_mock!(@method [$name $model $plan [$($filter)?]] [] $($methods)*);
    };
    (@method $head:tt [$($done:tt)*] async fn $method:ident(&self $($args:tt)*) -> $($rest:tt)*) => {
        repo_mock!(@output $head [$($done)*] $method ($($args)*) [] $($rest)*);
    };
    (@output $head:tt [$($done:tt)*] $method:ident $args:tt [$($output:tt)*] ; $($rest:tt)*) => {
        repo_mock!(@method $head [$($done)* [$method $args ($($output)*)]] $($rest)*);
    };
    (@output $head:tt [$($done:tt)*] $method:ident $args:tt [$($output:tt)*] $next:tt $($rest:tt)*) => {
        repo_mock!(@output $head [$($done)*] $method $args [$($output)* $next] $($rest)*);
    };
    (@method [$name:ident $model:ident $plan:ident [$($filter:ident)?]]
        [$([$method:ident ($($args:tt)*) ($($output:tt)*)])*]) => {
        mockall::mock! {
            pub $name {}

            #[async_trait]
            impl crate::repo::traits::CrudRepoTrait<$model, $plan> for $name {
                async fn get_all(&self, limit: Option<u64>, offset: Option<u64>) -> ymir_core::errors::Outcome<Vec<$model>>;
                async fn get_by_id(&self, id: &str) -> ymir_core::errors::Outcome<$model>;
                async fn create(&self, plan: $plan) -> ymir_core::errors::Outcome<$model>;
                async fn update(&self, model: $model) -> ymir_core::errors::Outcome<$model>;
                async fn delete(&self, id: &str) -> ymir_core::errors::Outcome<()>;
            }

            $(
            #[async_trait]
            impl crate::repo::traits::PagedRepoTrait for $name {
                type Filter = $filter;
                type Item = $model;
                async fn find_page(&self, filter: &$filter, page: &crate::ListPage) -> ymir_core::errors::Outcome<crate::Listed<$model>>;
            }
            )?

            #[async_trait]
            impl $name for $name {
                $(async fn $method(&self $($args)*) -> $($output)*;)*
            }
        }
    };
}
